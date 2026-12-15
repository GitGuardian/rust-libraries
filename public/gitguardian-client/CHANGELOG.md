# Changelog

## [0.6.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.5.3...gitguardian-client-v0.6.0) - 2026-12-15

### Added

- [**breaking**] add AI agents to endpoint registration users

## [0.5.3](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.5.2...gitguardian-client-v0.5.3) - 2026-12-11

### Added

- retry a 429 response with a Retry-After header

## [0.5.2](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.5.1...gitguardian-client-v0.5.2) - 2026-12-10

### Added

- let a retry policy repeat POST requests and limit the retry time

## [0.5.1](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.5.0...gitguardian-client-v0.5.1) - 2026-12-09

### Other

- raise the minimum Rust version to 1.89

## [0.5.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.4.0...gitguardian-client-v0.5.0) - 2026-12-09

### Added

- *(gitguardian-api)* [**breaking**] support kubeconfig honeytokens in endpoint deployments
- *(gitguardian-api)* add endpoint registration
- *(gitguardian-api)* [**breaking**] add GET /v1/token and fix the OAuth token exchange for ggshield login

### Other

- Merge pull request #77 from GitGuardian/alanthouvenin/END-1887/migrate-machine-setup

## [0.3.2](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.3.1...gitguardian-client-v0.3.2) - 2026-12-02

### Added

- add machine enrollment and machine access token renewal

## [0.3.1](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.3.0...gitguardian-client-v0.3.1) - 2026-12-01

### Added

- add a retry policy to the ureq client

## [0.3.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.2.0...gitguardian-client-v0.3.0) - 2026-11-30

### Added

- allow passing custom headers

### Other

- add usage example docstrings to client

## [0.2.0](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.1.1...gitguardian-client-v0.2.0) - 2026-11-26

### Added

- [**breaking**] build ApiConfig from an ApiUrl

## [0.1.1](https://github.com/GitGuardian/rust-libraries/compare/gitguardian-client-v0.1.0...gitguardian-client-v0.1.1) - 2026-11-13

### Added

- implement Debug for the client Pages types

### Other

- reorganize as generic rust library monorepo

## [0.1.0] - 2026-09-25

### Added

- create bindings matching `py-gitguardian` coverage
- add clients for `ureq` and `reqwest` frameworks

[0.1.0]: https://github.com/GitGuardian/rust-libraries/releases/tag/v0.1.0
