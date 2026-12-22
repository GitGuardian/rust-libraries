# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.2](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.6.1...gitguardian-api-v0.6.2) - 2026-12-21

### Added

- add the request that logs one MCP activity

### Fixed

- leave the tool input out of the Debug of an MCP activity

## [0.6.1](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.6.0...gitguardian-api-v0.6.1) - 2026-12-17

### Added

- *(gitguardian-api)* add the agent activity requests

## [0.6.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.5.3...gitguardian-api-v0.6.0) - 2026-12-15

### Added

- [**breaking**] add AI agents to endpoint registration users

## [0.5.2](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.5.1...gitguardian-api-v0.5.2) - 2026-12-10

### Added

- [**breaking**] keep the response body in ApiError::Deserialize

### Other

- Merge pull request #91 from GitGuardian/6d7a/deserialize-error-body
- release v0.5.2

## [0.5.1](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.5.0...gitguardian-api-v0.5.1) - 2026-12-09

### Added

- add POST /v1/token/revoke

### Other

- raise the minimum Rust version to 1.89

## [0.5.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.4.0...gitguardian-api-v0.5.0) - 2026-12-09

### Added

- *(gitguardian-api)* [**breaking**] support kubeconfig honeytokens in endpoint deployments
- *(gitguardian-api)* add endpoint registration
- *(gitguardian-api)* [**breaking**] add GET /v1/token and fix the OAuth token exchange for ggshield login

### Other

- Merge pull request #77 from GitGuardian/alanthouvenin/END-1887/migrate-machine-setup

## [0.4.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.3.4...gitguardian-api-v0.4.0) - 2026-12-04

### Fixed

- [**breaking**] sync optional values to what the platform sends

## [0.3.4](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.3.3...gitguardian-api-v0.3.4) - 2026-12-03

### Added

- derive Serialize on API response models

## [0.3.3](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.3.2...gitguardian-api-v0.3.3) - 2026-12-03

### Added

- add secrets:revoke to ApiTokenScope

## [0.3.2](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.3.1...gitguardian-api-v0.3.2) - 2026-12-02

### Added

- add machine enrollment and machine access token renewal
- add Versions and WithVersions to read the API version headers

## [0.3.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.2.0...gitguardian-api-v0.3.0) - 2026-11-30

### Added

- add payload size limit and scan preference defaults to ServerMetadata
- add ApiError::detail
- [**breaking**] add match indexes and missing policy break fields
- add string conversions and missing scopes to ApiTokenScope

## [0.2.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.1.1...gitguardian-api-v0.2.0) - 2026-11-26

### Added

- [**breaking**] build ApiConfig from an ApiUrl

## [0.1.1](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-api-v0.1.0...gitguardian-api-v0.1.1) - 2026-11-13

### Added

- implement common traits for gitguardian-api public types

### Other

- reorganize as generic rust library monorepo
