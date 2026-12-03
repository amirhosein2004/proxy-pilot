use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Parser, Subcommand};

use crate::config::{AppConfig, ProfileConfig};
use crate::core::ProxyCore;
use crate::core::xray::XrayCore;
use crate::engine::Watchdog;
use crate::engine::benchmark::benchmark_profiles;
use crate::error::{PilotError, Result};
use crate::notify::Notifier;
use crate::notify::bale::BaleNotifier;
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
        /// Optional inline `vless://...` links or `name,tag` entries
        links: Vec<String>,
    },
    /// Remove a proxy profile by name
    Remove {
        #[arg(short, long, default_value = "/etc/proxy-pilot/config.yaml")]
        config: PathBuf,
        #[arg(long)]
        name: String,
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
        Commands::Add {
            config,
            name,
            tag,
            priority,
        } => add_profile(&config, name, tag, priority).await,
        Commands::Import {
            config,
            file,
            links,
        } => import_profiles(&config, file.as_deref(), &links).await,
        Commands::Remove { config, name } => remove_profile(&config, &name).await,
        Commands::List { config } => list_profiles(&config).await,
        Commands::Benchmark { config } => run_benchmark(&config, false).await,
        Commands::Prune { config } => run_benchmark(&config, true).await,
    }
}

fn build_core(cfg: &AppConfig) -> Result<Box<dyn ProxyCore>> {
    match cfg.core.kind.as_str() {
        "xray" => Ok(Box::new(XrayCore::new(
            &cfg.core.binary_path,
            &cfg.core.config_path,
            cfg.core.service_name.clone(),
        ))),
        other => Err(PilotError::Config(format!(
            "unsupported core kind: {other}"
        ))),
    }
}

fn build_notifiers(cfg: &AppConfig) -> Result<Vec<Box<dyn Notifier>>> {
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

async fn run_daemon(config_path: &Path) -> Result<()> {
    let cfg = AppConfig::load(config_path).await?;
    let core = build_core(&cfg)?;
    let probe: Box<dyn HealthProbe> = Box::new(HttpHealthProbe::new(
        &cfg.core.local_proxy,
        Duration::from_secs(cfg.probe.timeout_secs),
    )?);
    let notifiers = build_notifiers(&cfg)?;

    let mut watchdog = Watchdog::new(cfg, core, probe, notifiers);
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

async fn add_profile(
    config_path: &Path,
    name: String,
    outbound_tag: String,
    priority: Option<u32>,
) -> Result<()> {
    let mut cfg = AppConfig::load_raw(config_path).await?;
    let next_priority =
        priority.unwrap_or_else(|| cfg.profiles.iter().map(|p| p.priority).max().unwrap_or(0) + 1);
    cfg.add_profile(ProfileConfig {
        name: name.clone(),
        outbound_tag,
        priority: next_priority,
    })?;
    cfg.save_atomic(config_path).await?;
    println!("Added profile '{name}' with priority {next_priority}.");
    Ok(())
}

async fn import_profiles(
    config_path: &Path,
    file_path: Option<&Path>,
    inline_links: &[String],
) -> Result<()> {
    let mut cfg = AppConfig::load_raw(config_path).await?;
    let lines = read_import_lines(file_path, inline_links).await?;
    let xray = XrayCore::new(
        &cfg.core.binary_path,
        &cfg.core.config_path,
        cfg.core.service_name.clone(),
    );

    let mut next_priority = cfg.profiles.iter().map(|p| p.priority).max().unwrap_or(0) + 1;
    let mut added = 0u32;

    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (name, tag) = if trimmed.starts_with("vless://") {
            let parsed = crate::core::xray::vless::parse_vless_uri(trimmed)?;
            xray.upsert_outbound(&parsed.outbound_tag, parsed.outbound_json)
                .await?;
            (parsed.name, parsed.outbound_tag)
        } else {
            match trimmed.split_once(',') {
                Some((n, t)) => (n.trim().to_string(), t.trim().to_string()),
                None => (trimmed.to_string(), trimmed.to_string()),
            }
        };

        if cfg
            .add_profile(ProfileConfig {
                name,
                outbound_tag: tag,
                priority: next_priority,
            })
            .is_ok()
        {
            next_priority += 1;
            added += 1;
        }
    }

    cfg.save_atomic(config_path).await?;
    println!("Imported {added} new profile(s).");
    Ok(())
}

async fn read_import_lines(
    file_path: Option<&Path>,
    inline_links: &[String],
) -> Result<Vec<String>> {
    if let Some(path) = file_path {
        let raw = tokio::fs::read_to_string(path).await.map_err(|err| {
            PilotError::Config(format!("failed to read {}: {err}", path.display()))
        })?;
        return Ok(raw.lines().map(ToString::to_string).collect());
    }
    if !inline_links.is_empty() {
        return Ok(inline_links.to_vec());
    }
    println!("Paste your vless:// links (one per line), then press Enter on an empty line:");
    let mut collected = Vec::new();
    let stdin = std::io::stdin();
    let mut buf = String::new();
    while stdin.read_line(&mut buf).is_ok() {
        let line = buf.trim().to_string();
        buf.clear();
        if line.is_empty() {
            break;
        }
        collected.push(line);
    }
    Ok(collected)
}

async fn remove_profile(config_path: &Path, name: &str) -> Result<()> {
    let mut cfg = AppConfig::load_raw(config_path).await?;
    cfg.remove_profile(name)?;
    cfg.save_atomic(config_path).await?;
    println!("Removed profile '{name}'.");
    Ok(())
}

async fn list_profiles(config_path: &Path) -> Result<()> {
    let mut cfg = AppConfig::load_raw(config_path).await?;
    cfg.profiles.sort_by_key(|p| p.priority);
    for p in &cfg.profiles {
        println!("[{}] {} (tag: {})", p.priority, p.name, p.outbound_tag);
    }
    Ok(())
}

async fn run_benchmark(config_path: &Path, prune_dead: bool) -> Result<()> {
    let mut cfg = AppConfig::load(config_path).await?;
    let core = build_core(&cfg)?;
    let probe = HttpHealthProbe::new(
        &cfg.core.local_proxy,
        Duration::from_secs(cfg.probe.timeout_secs),
    )?;
    let results =
        benchmark_profiles(core.as_ref(), &probe, &cfg.profiles, &cfg.probe.targets).await?;

    for res in &results {
        match res.latency {
            Some(lat) => println!("OK   {:15} {:>4} ms", res.profile.name, lat.as_millis()),
            None => println!(
                "FAIL {:15} {}",
                res.profile.name,
                res.error.as_deref().unwrap_or("unknown error")
            ),
        }
    }

    if prune_dead {
        let healthy: Vec<ProfileConfig> = results
            .into_iter()
            .filter(|r| r.is_healthy())
            .enumerate()
            .map(|(idx, mut r)| {
                r.profile.priority = (idx + 1) as u32;
                r.profile
            })
            .collect();
        if healthy.is_empty() {
            println!("No healthy profiles found; config.yaml left unchanged.");
        } else {
            let removed = cfg.profiles.len().saturating_sub(healthy.len());
            cfg.profiles = healthy;
            cfg.save_atomic(config_path).await?;
            println!("Pruned {removed} dead profile(s) and saved sorted healthy list.");
        }
    }
    Ok(())
}
