# Configuration Reference

The live configuration file is stored at `/etc/proxy-pilot/config.yaml` (never commit it to Git; commit only `config.example.yaml`).

## Sections

### `core`
Defines which proxy core `proxy-pilot` manages.

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `kind` | string | `"xray"` | Proxy core adapter (`"xray"`; planned: `"singbox"`). |
| `binary_path` | string | `"/var/lib/proxy-pilot/bin/xray"` | Path to the managed core binary. |
| `config_path` | string | `"/usr/local/etc/xray/config.json"` | Path to the core's runtime config file (updated atomically). |
| `service_name` | string | `"xray"` | `systemd` service name for reloading/restarting the core. |
| `local_proxy` | string | `"socks5h://127.0.0.1:10808"` | Fixed local proxy endpoint used by health probes. |

### `routing` (Planned)
Controls how traffic sent to the fixed local proxy is routed without enabling TUN mode:
- `mode: "whitelist"` (recommended on Iran servers): Only listed domains (`telegram.org`, `googleapis.com`, `docker.io`, `youtube.com`, etc.) go through the proxy tunnel; everything else goes `direct`.
- `mode: "bypass_ir"`: All traffic goes through the proxy tunnel except `geosite:ir` and `geoip:ir`.

### `profiles`
Ordered list of proxy outbound profiles (`name`, `outbound_tag`, `priority`). Lower `priority` number = higher preference during failover.

### `probe`
Controls health checks, anti-flapping, and auto-recovery:
- `interval_secs`: Seconds between periodic health checks (default `30`).
- `timeout_secs`: Per-target HTTP timeout in seconds (default `8`).
- `failure_threshold`: Consecutive failures before switching away from the active profile (default `3`).
- `recovery_threshold`: Consecutive successes before marking an unhealthy profile healthy again (default `2`).
- `targets`: List of `{ name, url, expected_status, blocked_status }` checked through `local_proxy` to distinguish tunnel outages from IP geo-blocks (`403` / `429`).

### `notify`
Controls VPN-independent alerts:
- `cooldown_secs`: Minimum seconds between repeated alerts of the same type (default `300`).
- `bale`: `{ enabled, bot_token, chat_id }`. In production, prefer setting `BALE_BOT_TOKEN` via environment variable instead of storing the raw token in `config.yaml`.
