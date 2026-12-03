# Documentation Index

- [Architecture Overview](architecture.md) — Core-agnostic design, module boundaries, failover state machine, and Linux FHS layout.

## Guides (`docs/guides/`)
- [Configuration Reference](guides/configuration.md) — Complete `config.yaml` schema, routing modes (`whitelist` / `bypass_ir`), and environment variables.
- [CLI Reference](guides/cli.md) — Subcommands, flags, and exit codes.
- [Operations & Troubleshooting](guides/operations.md) — Linux `systemd` deployment, Docker/GitLab Runner integration, rollback, and outage troubleshooting.
- [Extending proxy-pilot](guides/extending.md) — How to add a new proxy core (`sing-box`) or notifier (SMS, Email, Heartbeat).

## Standards (`docs/standards/`)
- [Coding Standards](standards/coding.md) — Rust style, size limits, HTTP/async hygiene, and Linux daemon standards.
- [Testing Standards](standards/testing.md) — Offline unit tests, trait mocking, `tempfile`, and bug reproduction.
- [Security Standards](standards/security.md) — Secret handling, `0600` permissions, atomic config writes, and checksum verification.
- [Git & Release Standards](standards/git.md) — Trunk-Based branching, branch naming, Conventional Commits, and SemVer releases.
