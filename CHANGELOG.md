# Changelog

All notable changes to `proxy-pilot` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.7.1](https://github.com/amirhosein2004/proxy-pilot/compare/v0.7.0...v0.7.1) (2026-12-04)


### Bug Fixes

* **notify:** configurable empty_profiles_reminder_secs and release-please secrets (v0.7.1) ([#8](https://github.com/amirhosein2004/proxy-pilot/issues/8)) ([f3c1c48](https://github.com/amirhosein2004/proxy-pilot/commit/f3c1c48cfe4620019b1ac48b7902aec0c957166d))

## [0.7.1](https://github.com/amirhosein2004/proxy-pilot/compare/v0.7.0...v0.7.1) (2026-12-04)

### Bug Fixes

* make empty-profiles reminder interval configurable via `notify.empty_profiles_reminder_secs` (default `300`s) and avoid systemd restart loops when 0 profiles exist
* pass `secrets: inherit` from `release-please.yml` to `release.yml` for automatic `crates.io` publishing

## [0.7.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.6.2...v0.7.0) (2026-12-04)


### Features

* **notify:** send alert when all profiles are removed or 0 profiles exist ([#7](https://github.com/amirhosein2004/proxy-pilot/issues/7)) ([d3a629e](https://github.com/amirhosein2004/proxy-pilot/commit/d3a629e9d156bdb2645d5c41ab299ff77c9d053d))

## [0.6.2](https://github.com/amirhosein2004/proxy-pilot/compare/v0.6.1...v0.6.2) (2026-12-04)

### Features & Docs

* add `proxy-pilot remove --all` flag to clear all saved profiles atomically
* embed `README.md` as crate-level rustdoc in `src/lib.rs` for `docs.rs`
* expand `docs/guides/cli.md` with all commands, flags, and examples

## [0.6.1](https://github.com/amirhosein2004/proxy-pilot/compare/v0.6.0...v0.6.1) (2026-12-04)

### Packaging & Docs

* prepare `Cargo.toml` metadata for crates.io and add automated `cargo publish` job to release workflow
* add macOS (`scripts/install-macos.sh`) and Windows (`scripts/install.ps1`) installer scripts
* update `README.md` with badges, macOS/Windows/Cargo install instructions, and quick usage

## [0.6.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.5.0...v0.6.0) (2026-12-04)


### Features

* add safe 24h auto-prune with direct host connectivity check ([df5804c](https://github.com/amirhosein2004/proxy-pilot/commit/df5804c2010e3fd17e80ced8f2c0d703536d8a40))

## [0.5.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.4.0...v0.5.0) (2026-12-04)


### Features

* add periodic non-disruptive background benchmarking ([378b64f](https://github.com/amirhosein2004/proxy-pilot/commit/378b64f0cb4183d85afd30f2d9cfb098bc8f3122))

## [0.4.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.3.0...v0.4.0) (2026-12-03)


### Features

* add parallel non-disruptive benchmark and auto-benchmark on import ([bfeb536](https://github.com/amirhosein2004/proxy-pilot/commit/bfeb5364f87d0ccae7f31454f72fcb5e98c33636))

## [Unreleased]

### Added
- Initial Rust project structure with core-agnostic traits (`ProxyCore`, `HealthProbe`, `Notifier`).
- Configuration template (`config.example.yaml`) and `systemd` unit (`deploy/proxy-pilot.service`).
- GitHub Actions CI (`fmt`, `clippy`, `test`) and static Linux `musl` Release workflows.
- Pre-commit configuration (`.pre-commit-config.yaml`) and technical documentation.
