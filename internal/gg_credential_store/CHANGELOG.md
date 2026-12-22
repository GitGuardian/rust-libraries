# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.9...gg_credential_store-v0.3.0) - 2026-12-22

### Added

- *(gg_credential_store)* [**breaking**] return the expiry date of an instance with its offset

## [0.2.9](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.8...gg_credential_store-v0.2.9) - 2026-12-22

### Added

- *(gg_credential_store)* add CredentialStore::clear_default_token_lifetimes
- *(gg_credential_store)* add CredentialStore::instances

## [0.2.8](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.7...gg_credential_store-v0.2.8) - 2026-12-21

### Added

- *(gg_credential_store)* add CredentialStore::instance_default_token_lifetime

## [0.2.7](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.6...gg_credential_store-v0.2.7) - 2026-12-17

### Fixed

- *(gg_credential_store)* keep the owner of a replaced auth_config.yaml
- *(gg_credential_store)* read the auth_config.yaml of the home owner

## [0.2.6](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.5...gg_credential_store-v0.2.6) - 2026-12-17

### Fixed

- use gg_fs 0.7.0

## [0.2.5](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.4...gg_credential_store-v0.2.5) - 2026-12-16

### Added

- *(gg_credential_store)* add CredentialStore::find_instance

### Fixed

- use gg_fs 0.6.0

## [0.2.4](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.3...gg_credential_store-v0.2.4) - 2026-12-10

### Other

- update gg_fs to 0.5 in gg_credential_store

## [0.2.3](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.2...gg_credential_store-v0.2.3) - 2026-12-09

### Other

- update secret-service and zbus to 6

## [0.2.2](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.1...gg_credential_store-v0.2.2) - 2026-12-09

### Other

- update windows-sys to 0.101

## [0.2.1](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.2.0...gg_credential_store-v0.2.1) - 2026-12-03

### Fixed

- write the machine token of an unsigned macOS caller to the machine file

## [0.2.0](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.1.2...gg_credential_store-v0.2.0) - 2026-12-02

### Added

- [**breaking**] add an interactive option to ReadRequest

## [0.1.2](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.1.1...gg_credential_store-v0.1.2) - 2026-11-30

### Added

- add builder methods to ReadRequest

## [0.1.1](https://github.com/GitGuardian/rust-libraries/compare/gg_credential_store-v0.1.0...gg_credential_store-v0.1.1) - 2026-11-26

### Added

- convert token types from and to their names

## [0.1.0](https://github.com/GitGuardian/rust-libraries/releases/tag/gg_credential_store-v0.1.0) - 2026-11-26

### Added

- store user tokens in secret service and the credential manager
- store tokens in the macos keychains
- add gg_credential_store crate

### Other

- use non-empty explicit token first
