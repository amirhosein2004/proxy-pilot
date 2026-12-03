use std::time::Duration;

use crate::config::{ProbeTarget, ProfileConfig};
use crate::core::ProxyCore;
use crate::error::Result;
use crate::probe::{HealthProbe, ProbeOutcome};

#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub profile: ProfileConfig,
    pub latency: Option<Duration>,
    pub error: Option<String>,
}

impl BenchmarkResult {
    pub fn is_healthy(&self) -> bool {
        self.latency.is_some()
    }
}

/// Test every profile through the proxy core, sort healthy profiles by lowest average latency,
/// and activate the fastest healthy profile if one exists.
pub async fn benchmark_profiles(
    core: &dyn ProxyCore,
    probe: &dyn HealthProbe,
    profiles: &[ProfileConfig],
    targets: &[ProbeTarget],
) -> Result<Vec<BenchmarkResult>> {
    let mut results = Vec::with_capacity(profiles.len());

    for profile in profiles {
        if let Err(err) = core.switch_profile(&profile.outbound_tag).await {
            results.push(BenchmarkResult {
                profile: profile.clone(),
                latency: None,
                error: Some(err.to_string()),
            });
            continue;
        }
        if let Err(err) = core.reload().await {
            results.push(BenchmarkResult {
                profile: profile.clone(),
                latency: None,
                error: Some(err.to_string()),
            });
            continue;
        }

        let (latency, error) = probe_profile(probe, targets).await?;
        results.push(BenchmarkResult {
            profile: profile.clone(),
            latency,
            error,
        });
    }

    results.sort_by_key(|r| r.latency.unwrap_or(Duration::MAX));

    if let Some(fastest) = results.iter().find(|r| r.is_healthy()) {
        core.switch_profile(&fastest.profile.outbound_tag).await?;
        core.reload().await?;
    }

    Ok(results)
}

async fn probe_profile(
    probe: &dyn HealthProbe,
    targets: &[ProbeTarget],
) -> Result<(Option<Duration>, Option<String>)> {
    let mut total = Duration::ZERO;
    for target in targets {
        match probe.check(target).await? {
            ProbeOutcome::Healthy { latency, .. } => total += latency,
            ProbeOutcome::GeoBlocked { status } => {
                return Ok((
                    None,
                    Some(format!("{} geo-blocked (HTTP {status})", target.name)),
                ));
            }
            ProbeOutcome::Unreachable { reason } => {
                return Ok((
                    None,
                    Some(format!("{} unreachable ({reason})", target.name)),
                ));
            }
        }
    }
    let avg = total / (targets.len().max(1) as u32);
    Ok((Some(avg), None))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;

    use super::*;

    struct MockBenchCore {
        active: Arc<Mutex<String>>,
    }

    #[async_trait]
    impl ProxyCore for MockBenchCore {
        fn name(&self) -> &'static str {
            "mock"
        }
        async fn is_installed(&self) -> bool {
            true
        }
        async fn install(&self) -> Result<()> {
            Ok(())
        }
        async fn active_profile(&self) -> Result<Option<String>> {
            Ok(Some(self.active.lock().unwrap().clone()))
        }
        async fn switch_profile(&self, outbound_tag: &str) -> Result<()> {
            *self.active.lock().unwrap() = outbound_tag.to_string();
            Ok(())
        }
        async fn reload(&self) -> Result<()> {
            Ok(())
        }
    }

    struct LatencyProbe {
        active: Arc<Mutex<String>>,
    }

    #[async_trait]
    impl HealthProbe for LatencyProbe {
        async fn check(&self, _target: &ProbeTarget) -> Result<ProbeOutcome> {
            let tag = self.active.lock().unwrap().clone();
            match tag.as_str() {
                "slow" => Ok(ProbeOutcome::Healthy {
                    status: 204,
                    latency: Duration::from_millis(350),
                }),
                "fast" => Ok(ProbeOutcome::Healthy {
                    status: 204,
                    latency: Duration::from_millis(80),
                }),
                _ => Ok(ProbeOutcome::Unreachable {
                    reason: "timeout".into(),
                }),
            }
        }
    }

    #[tokio::test]
    async fn benchmarks_sorts_by_latency_and_activates_fastest() {
        let active = Arc::new(Mutex::new(String::new()));
        let core = MockBenchCore {
            active: Arc::clone(&active),
        };
        let probe = LatencyProbe {
            active: Arc::clone(&active),
        };
        let profiles = vec![
            ProfileConfig {
                name: "slow-node".into(),
                outbound_tag: "slow".into(),
                priority: 1,
            },
            ProfileConfig {
                name: "dead-node".into(),
                outbound_tag: "dead".into(),
                priority: 2,
            },
            ProfileConfig {
                name: "fast-node".into(),
                outbound_tag: "fast".into(),
                priority: 3,
            },
        ];
        let targets = vec![ProbeTarget {
            name: "youtube".into(),
            url: "https://www.youtube.com/generate_204".into(),
            expected_status: vec![204],
            blocked_status: vec![403, 429],
        }];

        let results = benchmark_profiles(&core, &probe, &profiles, &targets)
            .await
            .unwrap();

        assert_eq!(results[0].profile.name, "fast-node");
        assert!(results[0].is_healthy());
        assert_eq!(results[1].profile.name, "slow-node");
        assert!(!results[2].is_healthy());
        assert_eq!(*active.lock().unwrap(), "fast");
    }
}
