# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2026-07-07

First public **v1** release: short-name registry only.

### Changed

- **Phone linking is now gated behind the `phone` Cargo feature (off by default).** The v1 wasm registers short names only; all phone messages, queries, state, and the `phone_link_fee_usaf` config field are compiled out unless built with `--features phone`.
- Phone numbers (phone build) are stored as bare digits, no leading `+`.

### Added

- Hardened name validation: dedicated `EmailNotAllowed` error for inputs containing `@`, plus rejection of non-ASCII / homoglyph input and stray dots outside the `.saf` suffix.
- Documentation aligned with the implemented v1 contract (phone content marked Phase 2 throughout).

## [0.2.0]

### Added

- CosmWasm contract implementation: name registry, exact-fee enforcement, dev-module-wallet fee routing, governance config, and `migrate`.
- `cw-multi-test` integration tests and JSON schema generation.
- Fee model: 50 SAF (name), 100 SAF (phone, phone build), governance-updatable, dev module wallet sink.
- Network configuration examples for Safrochain testnet and mainnet; testnet deployment.
- CI workflows for documentation, link checks, and license validation.
