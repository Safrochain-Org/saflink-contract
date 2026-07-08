# Roadmap

Implementation phases for SafHandle contract and ecosystem.

## Phase 1 — Specification

**Status: Done**

- [x] Open-source repository scaffold
- [x] Contract API specification
- [x] Fee and governance documentation
- [x] Network configuration examples
- [x] CI for documentation and repo hygiene

## Phase 2 — Contract implementation

**Status: Done**

- [x] CosmWasm contract (`contracts/safhandle/`) — name registry
- [x] Unit tests and `cw-multi-test` integration tests
- [x] Hardened name validation (lowercase, alphanumeric + hyphen, anti-email, anti-unicode)
- [x] WASM optimizer build pipeline
- [x] Deployment script (`scripts/deploy-testnet.sh`)
- [ ] Third-party contract audit (recommended before mainnet)

## Phase 3 — Testnet launch

**Status: In progress**

- [x] Deploy to `safro-testnet-1`
- [x] Publish contract address in [config/testnet.json](../config/testnet.json)
- [ ] SDK testnet integration ([safhandle-sdk](https://github.com/Safrochain-Org/safhandle-sdk))
- [ ] Wallet partner integrations (beta)
- [ ] Community testing and feedback

## Phase 4 — Mainnet launch

**Status: Planned**

- [ ] Governance proposal for mainnet deployment
- [ ] Deploy to `safrochain-1`
- [ ] Publish WASM checksums and code ID
- [ ] Safroutine Hub and ecosystem dApp integration

## Phase 5 — Phone linking & verification

**Status: Deferred (built behind the `phone` Cargo feature, off in v1)**

- [ ] Ship the `phone` feature in a deployed wasm (`LinkPhone` / `ReleasePhone`, phone registry, resolution)
- [ ] Off-chain OTP verification service
- [ ] `mark_phone_verified` authorization model
- [ ] SDK verification flow
- [ ] Wallet UX for verified vs unverified phones

## Phase 6 — Enhancements (research)

- [ ] Name renewal / expiration
- [ ] Subdomain support (`pay.john.saf`)
- [ ] Multi-name premium tier
- [ ] Hashed phone keys with ZK ownership proofs
- [ ] IBC cross-chain resolution

## How to contribute

Pick an unclaimed item and open an issue or PR. See [CONTRIBUTING.md](../CONTRIBUTING.md).

## Milestone tracking

Milestones are tracked via [GitHub Milestones](https://github.com/Safrochain-Org/safhandle-contract/milestones) once the repository is published.
