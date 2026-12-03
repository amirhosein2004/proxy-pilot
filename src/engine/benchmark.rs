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
