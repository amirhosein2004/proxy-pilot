# proxy-pilot

Core-agnostic proxy health monitor, automatic failover daemon, and multi-channel alerting tool written in Rust for Linux servers (designed for Iran server deployments).

## Features (Planned & Roadmap)

- **Real End-to-End Health Probes:** Tests actual access to sanctioned/filtered targets (e.g. Gemini, YouTube, Telegram) through the active proxy, distinguishing tunnel outages from IP geo-blocks (`403` / `429`).
- **Automatic Failover & Anti-Flapping:** Switches to the next healthy proxy profile only after consecutive failures (`failure_threshold`), and automatically recovers previously failed profiles (`recovery_threshold`).
- **VPN-Independent Alerting:**
  - **Bale Bot API** (default Iranian messenger channel)
  - Planned: **Heartbeat / Dead Man's Switch**, **Iranian SMS**, **Email**, **Webhook**
- **Core-Agnostic Architecture:** Starts with **Xray** (including automatic installation and profile management), designed to support **sing-box** and other cores without changing the engine.
- **Single Static Binary:** Distributed via GitHub Releases (`musl` static Linux binaries) with zero runtime dependencies on the target server.

## Documentation

See [`docs/README.md`](docs/README.md) for the full technical documentation index, architecture overview, coding standards, and extension guides.

## License

MIT
