mod profiles;

use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Parser, Subcommand};

use crate::config::AppConfig;
use crate::core::ProxyCore;
use crate::core::xray::XrayCore;
use crate::engine::Watchdog;
use crate::error::{PilotError, Result};
use crate::notify::bale::BaleNotifier;
use crate::notify::{AlertEvent, AlertSeverity, Notifier};
use crate::probe::HealthProbe;
use crate::probe::http::HttpHealthProbe;

#[derive(Debug, Parser)]
#[command(
    name = "proxy-pilot",
    version,
    about = "Proxy health monitor and automatic failover daemon"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Interactive setup wizard
    Setup,
    /// Run the monitoring and failover daemon
    Run {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
    /// Show current proxy core and profile status
    Status {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
    /// Inspect the transparent split-tunnel setup (Linux)
    Transparent {
        #[command(subcommand)]
        command: TransparentCommand,
    },
    /// Add a new proxy profile to config.yaml (appends without removing existing profiles)
    Add {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
        #[arg(long)]
        name: String,
        #[arg(long)]
        tag: String,
        #[arg(long)]
        priority: Option<u32>,
    },
    /// Import profiles from a file, inline arguments, or interactive paste (`vless://...` or `name,tag`)
    Import {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
        #[arg(short, long)]
        file: Option<PathBuf>,
        /// Skip running automatic parallel benchmark after importing
        #[arg(long)]
        no_benchmark: bool,
        /// Optional inline `vless://...` links or `name,tag` entries
        links: Vec<String>,
    },
    /// Remove a proxy profile by name, or remove all profiles with --all
    Remove {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
        #[arg(long, required_unless_present = "all", conflicts_with = "all")]
        name: Option<String>,
        /// Remove all saved proxy profiles from config.yaml
        #[arg(long, conflicts_with = "name")]
        all: bool,
    },
    /// List all saved proxy profiles
    List {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
    /// Test all profiles, rank healthy ones by lowest ping, and activate the fastest
    Benchmark {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
    /// Test all profiles and remove dead/unhealthy ones from config.yaml
    Prune {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
    /// Enable and start proxy-pilot and the proxy core systemd services (Linux)
    Enable {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
    /// Disable and stop proxy-pilot and the proxy core systemd services (Linux)
    Disable {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
pub enum TransparentCommand {
    /// Report transparent proxy configuration and Linux service status
    Status {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
    },
}

pub async fn dispatch(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Setup => {
            println!("Interactive setup wizard is planned for the next milestone.");
            println!("For now, copy config.example.yaml to /etc/proxy-pilot/config.yaml.");
            Ok(())
        }
        Commands::Run { config } => run_daemon(&config).await,
        Commands::Status { config } => show_status(&config).await,
        Commands::Transparent {
            command: TransparentCommand::Status { config },
        } => show_transparent_status(&config).await,
        Commands::Add {
            config,
            name,
            tag,
            priority,
        } => profiles::add_profile(&config, name, tag, priority).await,
        Commands::Import {
            config,
            file,
            no_benchmark,
            links,
        } => profiles::import_profiles(&config, file.as_deref(), &links, !no_benchmark).await,
        Commands::Remove { config, name, all } => {
            if all {
                profiles::remove_all_profiles(&config).await
            } else if let Some(name) = name {
                profiles::remove_profile(&config, &name).await
            } else {
                Err(PilotError::Config(
                    "either --name <NAME> or --all must be provided".into(),
                ))
            }
        }
        Commands::List { config } => profiles::list_profiles(&config).await,
        Commands::Benchmark { config } => profiles::run_benchmark(&config, false).await,
        Commands::Prune { config } => profiles::run_benchmark(&config, true).await,
        Commands::Enable { config } => toggle_services(&config, true).await,
        Commands::Disable { config } => toggle_services(&config, false).await,
    }
}

pub(super) fn build_core(cfg: &AppConfig) -> Result<Box<dyn ProxyCore>> {
    match cfg.core.kind.as_str() {
        "xray" => Ok(Box::new(
            XrayCore::new(
                &cfg.core.binary_path,
                &cfg.core.config_path,
                cfg.core.service_name.clone(),
            )
            .with_transparent(cfg.routing.transparent.enabled),
        )),
        other => Err(PilotError::Config(format!(
            "unsupported core kind: {other}"
        ))),
    }
}

pub(super) fn build_notifiers(cfg: &AppConfig) -> Result<Vec<Box<dyn Notifier>>> {
    let mut list: Vec<Box<dyn Notifier>> = Vec::new();
    if let Some(bale) = &cfg.notify.bale
        && bale.enabled
    {
        list.push(Box::new(BaleNotifier::new(
            bale.resolved_token(),
            bale.chat_id.clone(),
        )?));
    }
    Ok(list)
}

pub(super) async fn notify_all(notifiers: &[Box<dyn Notifier>], event: &AlertEvent) {
    for notifier in notifiers {
        if let Err(err) = notifier.send(event).await {
            tracing::warn!(
                channel = notifier.channel_name(),
                error = %err,
                "failed to send alert notification"
            );
        }
    }
}

async fn run_daemon(config_path: &Path) -> Result<()> {
    let cfg = loop {
        let raw = AppConfig::load_raw(config_path).await?;
        let notifiers = build_notifiers(&raw)?;
        if !raw.profiles.is_empty() {
            raw.validate()?;
            break raw;
        }
        let reminder_secs = raw.notify.empty_profiles_reminder_secs;
        if reminder_secs > 0 {
            notify_all(
                &notifiers,
                &AlertEvent {
                    severity: AlertSeverity::Critical,
                    title: "No proxy profiles configured".into(),
                    message: "0 proxy profiles found in config.yaml. Please import new profiles (`proxy-pilot import`).".into(),
                },
            )
            .await;
        }
        let wait_secs = if reminder_secs > 0 { reminder_secs } else { 30 };
        tracing::warn!(
            retry_secs = wait_secs,
            "no proxy profiles configured; waiting before re-checking config"
        );
        tokio::time::sleep(Duration::from_secs(wait_secs)).await;
    };
    let notifiers = build_notifiers(&cfg)?;
    if cfg.routing.transparent.enabled {
        sync_transparent_routing(&cfg).await?;
    }
    let timeout = Duration::from_secs(cfg.probe.timeout_secs);
    let core = build_core(&cfg)?;
    let probe: Box<dyn HealthProbe> =
        Box::new(HttpHealthProbe::new(&cfg.core.local_proxy, timeout)?);

    let mut watchdog = Watchdog::new(cfg, core, probe, notifiers)
        .with_direct_probe(Box::new(HttpHealthProbe::direct(timeout)?))
        .with_periodic_benchmark(
            Some(config_path.to_path_buf()),
            Box::new(move |endpoint| Ok(Box::new(HttpHealthProbe::new(endpoint, timeout)?))),
        );
    watchdog.run_forever().await
}

async fn show_status(config_path: &Path) -> Result<()> {
    let cfg = AppConfig::load_raw(config_path).await?;
    let core = build_core(&cfg)?;
    let installed = core.is_installed().await;
    let active = core.active_profile().await.unwrap_or(None);

    println!("Core:      {} (installed: {installed})", core.name());
    println!("Active:    {}", active.as_deref().unwrap_or("unknown"));
    println!("Profiles:  {}", cfg.profiles.len());
    println!("Targets:   {}", cfg.probe.targets.len());
    Ok(())
}

#[cfg(not(target_os = "linux"))]
async fn show_transparent_status(_config_path: &Path) -> Result<()> {
    println!("Transparent proxy is supported only on Linux.");
    Ok(())
}

#[cfg(target_os = "linux")]
async fn show_transparent_status(config_path: &Path) -> Result<()> {
    let cfg = AppConfig::load_raw(config_path).await?;
    let transparent = &cfg.routing.transparent;
    println!("routing.transparent.enabled: {}", transparent.enabled);
    show_xray_transparent_status(&cfg).await;

    for service in ["dnsmasq", "proxy-pilot-tproxy"] {
        let output = tokio::process::Command::new("systemctl")
            .args(["is-active", service])
            .output()
            .await;
        match output {
            Ok(output) if !output.stdout.is_empty() => {
                println!(
                    "{service}: {}",
                    String::from_utf8_lossy(&output.stdout).trim()
                );
            }
            Ok(output) => {
                let error = String::from_utf8_lossy(&output.stderr);
                println!(
                    "{service}: unavailable ({}, {})",
                    output.status,
                    error.trim()
                );
            }
            Err(err) => println!("{service}: unable to run systemctl ({err})"),
        }
    }

    show_nft_status(&transparent.nft_table, &transparent.nft_set).await;

    let drop_in = &transparent.dnsmasq_conf_path;
    match tokio::fs::metadata(drop_in).await {
        Ok(metadata) if metadata.is_file() => println!("dnsmasq drop-in {drop_in}: present"),
        Ok(_) => println!("dnsmasq drop-in {drop_in}: expected a regular file"),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            println!("dnsmasq drop-in {drop_in}: missing");
        }
        Err(err) => println!("dnsmasq drop-in {drop_in}: unavailable ({err})"),
    }
    show_docker_dns_status().await;
    Ok(())
}

#[cfg(target_os = "linux")]
async fn show_xray_transparent_status(cfg: &AppConfig) {
    use crate::core::xray::transparent::{
        has_dns_inbound, has_dns_routing_rule, has_tproxy_inbound,
    };

    if cfg.core.kind != "xray" {
        println!(
            "Xray config: skipped (configured core is {})",
            cfg.core.kind
        );
        return;
    }
    let xray = XrayCore::new(
        &cfg.core.binary_path,
        &cfg.core.config_path,
        cfg.core.service_name.clone(),
    );
    match xray.read_config_json().await {
        Ok(config) => {
            for (check, present) in [
                ("tproxy-in inbound", has_tproxy_inbound(&config)),
                ("dns-in inbound", has_dns_inbound(&config)),
                ("dns-in routing rule", has_dns_routing_rule(&config)),
            ] {
                let status = if present { "present" } else { "missing" };
                println!("Xray {check}: {status}");
            }
        }
        Err(err) => println!("Xray config: unavailable ({err})"),
    }
}

#[cfg(target_os = "linux")]
async fn show_nft_status(table: &str, set: &str) {
    let output = tokio::process::Command::new("nft")
        .args(["--json", "--terse", "list", "ruleset"])
        .output()
        .await;
    match output {
        Ok(output) if output.status.success() => {
            match parse_nft_status(&output.stdout, table, set) {
                Ok((table_exists, set_exists)) => {
                    let presence = |exists| if exists { "present" } else { "missing" };
                    println!("nftables table inet {table}: {}", presence(table_exists));
                    println!("nftables set @{set}: {}", presence(set_exists));
                }
                Err(err) => println!("nftables: invalid ruleset JSON ({err})"),
            }
        }
        Ok(output) => {
            let error = String::from_utf8_lossy(&output.stderr);
            println!(
                "nftables: unavailable ({}, {})",
                output.status,
                error.trim()
            );
        }
        Err(err) => println!("nftables: unable to run nft ({err})"),
    }
}

#[cfg(any(target_os = "linux", test))]
fn parse_nft_status(raw: &[u8], table: &str, set: &str) -> serde_json::Result<(bool, bool)> {
    #[derive(serde::Deserialize)]
    struct Ruleset {
        nftables: Vec<serde_json::Value>,
    }

    let ruleset: Ruleset = serde_json::from_slice(raw)?;
    let table_exists = ruleset.nftables.iter().any(|entry| {
        let object = &entry["table"];
        object["family"] == "inet" && object["name"] == table
    });
    let set_exists = ruleset.nftables.iter().any(|entry| {
        let object = &entry["set"];
        object["family"] == "inet" && object["table"] == table && object["name"] == set
    });
    Ok((table_exists, set_exists))
}

#[cfg(target_os = "linux")]
async fn show_docker_dns_status() {
    let path = "/etc/docker/daemon.json";
    match tokio::fs::read_to_string(path).await {
        Ok(raw) => match parse_docker_dns(&raw) {
            Ok(servers) if servers.is_empty() => println!("Docker DNS ({path}): not configured"),
            Ok(servers) => {
                let addresses: Vec<_> = servers.iter().map(ToString::to_string).collect();
                println!("Docker DNS ({path}): {}", addresses.join(", "));
            }
            Err(err) => println!("Docker DNS ({path}): invalid configuration ({err})"),
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            println!("Docker DNS ({path}): file missing");
        }
        Err(err) => println!("Docker DNS ({path}): unavailable ({err})"),
    }
}

#[cfg(any(target_os = "linux", test))]
fn parse_docker_dns(raw: &str) -> serde_json::Result<Vec<std::net::IpAddr>> {
    let mut config: serde_json::Map<String, serde_json::Value> = serde_json::from_str(raw)?;
    config
        .remove("dns")
        .map_or_else(|| Ok(Vec::new()), serde_json::from_value)
}

async fn toggle_services(config_path: &Path, enable: bool) -> Result<()> {
    let core_service = AppConfig::load_raw(config_path)
        .await
        .map(|cfg| cfg.core.service_name)
        .unwrap_or_else(|_| "xray".to_string());

    let (action, services): (&str, [&str; 2]) = if enable {
        ("enable", [core_service.as_str(), "proxy-pilot"])
    } else {
        ("disable", ["proxy-pilot", core_service.as_str()])
    };

    let status = tokio::process::Command::new("systemctl")
        .arg(action)
        .arg("--now")
        .args(services)
        .status()
        .await
        .map_err(|err| {
            PilotError::Core(format!(
                "failed to run `systemctl {action} --now`: {err} (this command requires Linux systemd)"
            ))
        })?;

    if !status.success() {
        return Err(PilotError::Core(format!(
            "`systemctl {action} --now {} {}` exited with {status} (try running with sudo)",
            services[0], services[1]
        )));
    }

    if enable {
        println!("Enabled and started '{}' and 'proxy-pilot'.", core_service);
    } else {
        println!("Disabled and stopped 'proxy-pilot' and '{}'.", core_service);
    }
    Ok(())
}

async fn sync_transparent_routing(cfg: &AppConfig) -> Result<()> {
    if cfg.core.kind == "xray" {
        let xray = XrayCore::new(
            &cfg.core.binary_path,
            &cfg.core.config_path,
            cfg.core.service_name.clone(),
        );
        let xray_changed = xray
            .sync_transparent_inbounds(
                cfg.routing.transparent.tproxy_port,
                cfg.routing.transparent.dns_port,
            )
            .await?;
        if xray_changed {
            xray.reload().await?;
        }
    }
    crate::core::xray::transparent::sync_dnsmasq_config(&cfg.routing).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_transparent_status_with_default_and_custom_config_paths() {
        let default_path = Path::new("/etc/proxy-pilot/config.yaml");
        let custom_path = Path::new("custom.yaml");
        for (extra_args, expected_path) in [
            (&[][..], default_path),
            (&["--config", "custom.yaml"][..], custom_path),
        ] {
            let args = ["proxy-pilot", "transparent", "status"]
                .into_iter()
                .chain(extra_args.iter().copied());
            let cli = Cli::try_parse_from(args).unwrap();
            let Commands::Transparent {
                command: TransparentCommand::Status { config },
            } = cli.command
            else {
                panic!("expected transparent status");
            };
            assert_eq!(config, expected_path);
        }
    }

    #[test]
    fn parses_docker_dns_addresses() {
        let servers =
            parse_docker_dns(r#"{"dns":["172.17.0.1","fd00::1"],"debug":false}"#).unwrap();
        assert_eq!(servers.len(), 2);
        assert_eq!(servers[0].to_string(), "172.17.0.1");
        assert_eq!(servers[1].to_string(), "fd00::1");
        for raw in [r#"{"debug":true}"#, r#"{"dns":[]}"#] {
            assert!(parse_docker_dns(raw).unwrap().is_empty());
        }
    }

    #[test]
    fn rejects_invalid_docker_dns_configuration() {
        for raw in [
            "{",
            "[]",
            r#"{"dns":null}"#,
            r#"{"dns":"172.17.0.1"}"#,
            r#"{"dns":["172.17.0.1",123]}"#,
            r#"{"dns":["invalid"]}"#,
        ] {
            assert!(parse_docker_dns(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn finds_only_the_configured_inet_table_and_set() {
        let raw = br#"{"nftables":[
            {"table":{"family":"inet","name":"custom"}},
            {"set":{"family":"inet","table":"custom","name":"custom_v4"}},
            {"set":{"family":"ip","table":"custom","name":"other_v4"}},
            {"set":{"family":"inet","table":"other","name":"other_v4"}}
        ]}"#;
        assert_eq!(
            parse_nft_status(raw, "custom", "custom_v4").unwrap(),
            (true, true)
        );
        assert_eq!(
            parse_nft_status(raw, "custom", "other_v4").unwrap(),
            (true, false)
        );
        assert_eq!(
            parse_nft_status(raw, "missing", "custom_v4").unwrap(),
            (false, false)
        );
        assert!(parse_nft_status(br#"{}"#, "custom", "custom_v4").is_err());
    }
}
