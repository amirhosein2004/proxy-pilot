# Changelog

All notable changes to `proxy-pilot` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.1.1](https://github.com/amirhosein2004/proxy-pilot/compare/v1.1.0...v1.1.1) (2026-12-26)


### Bug Fixes

* **transparent:** self-heal missing TPROXY policy routing rules in watchdog ([#21](https://github.com/amirhosein2004/proxy-pilot/issues/21)) ([35915cc](https://github.com/amirhosein2004/proxy-pilot/commit/35915cc4d0dec9ada722dca3d6f349b15c180690))

## [1.1.0](https://github.com/amirhosein2004/proxy-pilot/compare/v1.0.1...v1.1.0) (2026-12-11)


### Features

* **install:** auto-install Xray and initialize config on macOS and Windows ([#18](https://github.com/amirhosein2004/proxy-pilot/issues/18)) ([9c3fb8d](https://github.com/amirhosein2004/proxy-pilot/commit/9c3fb8dbb65c62dd9926c19b6f07aa32fe0db7dd))

## [1.0.1](https://github.com/amirhosein2004/proxy-pilot/compare/v1.0.0...v1.0.1) (2026-12-11)


### Bug Fixes

* **install:** align Xray binary path and initialize minimal Xray config ([#16](https://github.com/amirhosein2004/proxy-pilot/issues/16)) ([0f5b12c](https://github.com/amirhosein2004/proxy-pilot/commit/0f5b12ced1c2e53743bb1cc15539bffa943de73f))

## [1.0.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.10.0...v1.0.0) (2026-12-11)


### Miscellaneous Chores

* prepare v1.0.0 release ([ad9b7b1](https://github.com/amirhosein2004/proxy-pilot/commit/ad9b7b13e222b58fa531cdeee96b7f63c0029163))

## [0.10.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.9.0...v0.10.0) (2026-12-11)


### Features

* **cli:** add transparent status diagnostics, UFW docs, and ShellCheck CI ([#13](https://github.com/amirhosein2004/proxy-pilot/issues/13)) ([d0373bd](https://github.com/amirhosein2004/proxy-pilot/commit/d0373bda913a5cc1dc21316ba86b5f353b698754))

## [Unreleased]

### Added

- Read-only `proxy-pilot transparent status` command for checking the Xray configuration, Linux services, `nftables` table and set, `dnsmasq` drop-in, and Docker DNS settings.
- UFW setup instructions for allowing DNS from Docker's private subnet range.
- ShellCheck in CI for all Bash scripts under `scripts/`.

## [0.9.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.8.0...v0.9.0) (2026-12-11)


### Features

* **xray:** add transparent proxy routing for Docker ([#11](https://github.com/amirhosein2004/proxy-pilot/issues/11)) ([97c0bd8](https://github.com/amirhosein2004/proxy-pilot/commit/97c0bd8dde8b8781352e9813c356ad28bb96c5e7))

## [0.8.0](https://github.com/amirhosein2004/proxy-pilot/compare/v0.7.1...v0.8.0) (2026-12-10)

### Features & Docs

* add `proxy-pilot enable` and `proxy-pilot disable` commands to manage `proxy-pilot` and proxy core `systemd` services
* document `enable`/`disable`, Linux `systemd` service controls, env var cleanup, and full uninstall in `docs/guides/cli.md`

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
