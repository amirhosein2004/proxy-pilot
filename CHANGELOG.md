# Changelog

All notable changes to `proxy-pilot` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial Rust project structure with core-agnostic traits (`ProxyCore`, `HealthProbe`, `Notifier`).
- Configuration template (`config.example.yaml`) and `systemd` unit (`deploy/proxy-pilot.service`).
- GitHub Actions CI (`fmt`, `clippy`, `test`) and static Linux `musl` Release workflows.
- Pre-commit configuration (`.pre-commit-config.yaml`) and technical documentation.
