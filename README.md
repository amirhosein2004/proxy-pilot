# proxy-pilot

[![Crates.io](https://img.shields.io/crates/v/proxy-pilot.svg)](https://crates.io/crates/proxy-pilot)
[![Release](https://img.shields.io/github/v/release/amirhosein2004/proxy-pilot)](https://github.com/amirhosein2004/proxy-pilot/releases)
[![CI](https://github.com/amirhosein2004/proxy-pilot/actions/workflows/ci.yml/badge.svg)](https://github.com/amirhosein2004/proxy-pilot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Core-agnostic proxy health monitor, automatic failover daemon, and multi-channel alerting tool written in Rust for Linux servers — battle-tested on restricted and geo-blocked networks.

---

## Demo

https://github.com/user-attachments/assets/1223e008-8e69-4de5-adb4-0fc0672bfd13

---

## Key Features

- **Real End-to-End Health Probes:** Tests actual access to filtered targets (Gemini, YouTube, Telegram) through the active proxy, distinguishing tunnel outages from IP geo-blocks (`403` / `429`).
- **Automatic Failover & Anti-Flapping:** Switches to the next healthy profile only after consecutive failures (`failure_threshold`), and automatically recovers profiles when healthy again.
- **Non-Disruptive Background Benchmarking:** Periodically (`benchmark_interval_secs: 900`) benchmarks all profiles in parallel in an isolated session without interrupting live traffic, re-ranking `priority` automatically.
- **Safe Auto-Prune:** Removes profiles dead for `24` hours straight (`auto_prune_after_hours`), guarded by a direct connectivity check (`direct_check_url`) so host internet outages never delete valid profiles.
- **VPN-Independent Alerting:** Sends critical alerts via **Bale Bot API** (planned: Heartbeat, SMS, Email, Webhook).
- **Optional Transparent Split-Tunnel for Docker (Linux Only):** Route only `routing.whitelist_domains` from Docker containers through Xray via `nftables` + `TPROXY` + `dnsmasq` — zero code or `HTTPS_PROXY` changes in your apps, while normal traffic bypasses Xray completely.
- **Single Static Binary:** Distributed via GitHub Releases (`musl` static Linux binaries) with zero runtime dependencies.

---

## Quick Install

### Linux (Recommended for Servers)
Downloads the static binary, verifies `SHA-256`, installs Xray if needed, sets up `/etc/proxy-pilot/config.yaml`, and enables `systemd`:

```bash
curl -fsSL https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/scripts/install.sh | sudo bash
```

### macOS (Intel & Apple Silicon)

```bash
curl -fsSL https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/scripts/install-macos.sh | bash
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/scripts/install.ps1 | iex
```

### Cargo (crates.io)

```bash
cargo install proxy-pilot --locked
```

> [!NOTE]
> `cargo install` only installs the `proxy-pilot` binary into `~/.cargo/bin` (it does not create `config.yaml`, install Xray, or set up `systemd`). Download [`config.example.yaml`](config.example.yaml) as `config.yaml`, then run `proxy-pilot import --config config.yaml` and `proxy-pilot run --config config.yaml`.

<details>
<summary><strong>Manual Install on Linux (without installer script)</strong></summary>

```bash
# 1. Download binary + checksum (replace amd64 with arm64 on ARM servers)
curl -fsSL -o proxy-pilot-linux-amd64 \
  https://github.com/amirhosein2004/proxy-pilot/releases/latest/download/proxy-pilot-linux-amd64
curl -fsSL -o proxy-pilot-linux-amd64.sha256 \
  https://github.com/amirhosein2004/proxy-pilot/releases/latest/download/proxy-pilot-linux-amd64.sha256
sha256sum -c proxy-pilot-linux-amd64.sha256
sudo install -m 0755 proxy-pilot-linux-amd64 /usr/local/bin/proxy-pilot

# 2. Config & systemd service
sudo mkdir -p /etc/proxy-pilot
sudo curl -fsSL -o /etc/proxy-pilot/config.yaml \
  https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/config.example.yaml
sudo chmod 600 /etc/proxy-pilot/config.yaml
sudo curl -fsSL -o /etc/systemd/system/proxy-pilot.service \
  https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/deploy/proxy-pilot.service
sudo systemctl daemon-reload
sudo systemctl enable --now proxy-pilot

# 3. Import your vless:// links
sudo proxy-pilot import
```

</details>

---

## Quick Usage

| Command | Description |
| --- | --- |
| `proxy-pilot import` | Import `vless://` profiles interactively |
| `proxy-pilot benchmark` | Benchmark all profiles in parallel and reorder by latency |
| `proxy-pilot prune` | Remove dead/unhealthy profiles |
| `proxy-pilot status` | Show active core and profile status |
| `proxy-pilot run` | Run the watchdog daemon in the foreground |

---

## Optional: Transparent Proxy for Docker Containers (Linux Only)

Running Dockerized projects on a Linux server? You do **not** need to set `HTTP_PROXY` / `HTTPS_PROXY` or modify application code to reach filtered domains (e.g. `api.telegram.org`).

1. Add the domain to `routing.whitelist_domains` in `/etc/proxy-pilot/config.yaml`.
2. Set `routing.transparent.enabled: true`.
3. Install the `nftables` helper script & service once:

```bash
sudo curl -fsSL -o /usr/local/bin/proxy-pilot-tproxy \
  https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/scripts/transparent-proxy.sh
sudo chmod 0755 /usr/local/bin/proxy-pilot-tproxy

sudo curl -fsSL -o /etc/systemd/system/proxy-pilot-tproxy.service \
  https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/deploy/proxy-pilot-tproxy.service

sudo systemctl daemon-reload
sudo systemctl enable --now proxy-pilot-tproxy
```

> [!TIP]
> Follow the full step-by-step guide (including `dnsmasq`, `/etc/docker/daemon.json`, verification, and rollback):
>
> **[`docs/guides/transparent-docker.md`](docs/guides/transparent-docker.md)**

> [!NOTE]
> **Windows & macOS:** This feature is Linux-only. Keep `routing.transparent.enabled: false` and use explicit proxy settings or a TUN client instead.

---

## Documentation

See [`docs/README.md`](docs/README.md) for the full documentation index, architecture overview, coding standards, and guides.

## License

MIT
