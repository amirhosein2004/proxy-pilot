pub mod benchmark;
pub mod state;

use std::time::{Duration, Instant};

use crate::config::AppConfig;
use crate::core::ProxyCore;
use crate::engine::state::{FailoverAction, FailoverState};
use crate::error::Result;
use crate::notify::{AlertEvent, AlertSeverity, Notifier};
use crate::probe::{HealthProbe, ProbeOutcome};

pub struct Watchdog {
    config: AppConfig,
    core: Box<dyn ProxyCore>,
    probe: Box<dyn HealthProbe>,
    notifiers: Vec<Box<dyn Notifier>>,
    state: FailoverState,
    last_critical_alert: Option<Instant>,
}

impl Watchdog {
    pub fn new(
        config: AppConfig,
        core: Box<dyn ProxyCore>,
        probe: Box<dyn HealthProbe>,
        notifiers: Vec<Box<dyn Notifier>>,
    ) -> Self {
        let state = FailoverState::new(config.profiles.clone(), config.probe.failure_threshold);
        Self {
            config,
            core,
            probe,
            notifiers,
            state,
            last_critical_alert: None,
        }
    }

    pub async fn run_forever(&mut self) -> Result<()> {
        let mut ticker =
            tokio::time::interval(Duration::from_secs(self.config.probe.interval_secs));
        tracing::info!(core = self.core.name(), "proxy-pilot watchdog started");

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    if let Err(err) = self.run_once().await {
                        tracing::error!(error = %err, "watchdog cycle failed");
                    }
                }
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("shutdown signal received, stopping watchdog");
                    break;
                }
            }
        }
        Ok(())
    }

    pub async fn run_once(&mut self) -> Result<()> {
        let (all_healthy, reason) = self.probe_all_targets().await?;
        match self.state.record_probe(all_healthy) {
            FailoverAction::Stay => {
                tracing::debug!("active profile is healthy");
            }
            FailoverAction::Degraded { failures } => {
                tracing::warn!(failures, %reason, "probe failed (anti-flapping buffer)");
            }
            FailoverAction::SwitchTo { from, to } => {
                tracing::warn!(%from, to = %to.name, %reason, "switching active profile");
                self.core.switch_profile(&to.outbound_tag).await?;
                self.core.reload().await?;
            }
            FailoverAction::AllUnhealthy { failed } => {
                tracing::error!(%failed, %reason, "all configured profiles are unhealthy");
                if self.can_send_critical_alert() {
                    self.last_critical_alert = Some(Instant::now());
                    self.notify_all(&AlertEvent {
                        severity: AlertSeverity::Critical,
                        title: "قطع کامل همه کانفیگ‌های پراکسی".into(),
                        message: format!(
                            "آخرین کانفیگ «{failed}» هم قطع شد ({reason}).\nهیچ کانفیگ سالمی برای سوییچ باقی نمانده است."
                        ),
                    })
                    .await;
                }
            }
        }
        Ok(())
    }

    async fn probe_all_targets(&self) -> Result<(bool, String)> {
        for target in &self.config.probe.targets {
            match self.probe.check(target).await? {
                ProbeOutcome::Healthy { .. } => continue,
                ProbeOutcome::GeoBlocked { status } => {
                    return Ok((
                        false,
                        format!("{} geo-blocked (HTTP {status})", target.name),
                    ));
                }
                ProbeOutcome::Unreachable { reason } => {
                    return Ok((false, format!("{} unreachable ({reason})", target.name)));
                }
            }
        }
        Ok((true, String::new()))
    }

    fn can_send_critical_alert(&self) -> bool {
        match self.last_critical_alert {
            None => true,
            Some(last) => last.elapsed() >= Duration::from_secs(self.config.notify.cooldown_secs),
        }
    }

    async fn notify_all(&self, event: &AlertEvent) {
        for notifier in &self.notifiers {
            if let Err(err) = notifier.send(event).await {
                tracing::error!(channel = notifier.channel_name(), error = %err, "alert delivery failed");
            }
        }
    }
}
