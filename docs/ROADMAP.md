# Roadmap

Implementation phases for SafHandle contract and ecosystem.

## Phase 1 — Specification (current)

**Status: In progress**

- [x] Open-source repository scaffold
- [x] Contract API specification
- [x] Fee and governance documentation
- [x] Phone linking spec (on-chain, verification deferred)
- [x] Network configuration examples
- [x] CI for documentation and repo hygiene

## Phase 2 — Contract implementation

**Target: Q3 2026**

- [ ] CosmWasm contract (`contracts/safhandle/`)
- [ ] Unit tests and `cw-multi-test` integration tests
- [ ] WASM optimizer build pipeline
- [ ] Deployment scripts (`deployment/`)
- [ ] Testnet deployment and address publication
- [ ] Contract audit (recommended before mainnet)

## Phase 3 — Testnet launch

**Target: Q3–Q4 2026**

- [ ] Deploy to `safro-testnet-1`
- [ ] Update [config/testnet.json](../config/testnet.json) with contract address
- [ ] SDK testnet integration ([safhandle-sdk](https://github.com/Safrochain-Org/safhandle-sdk))
- [ ] Wallet partner integrations (beta)
- [ ] Community testing and feedback

## Phase 4 — Mainnet launch

**Target: Q4 2026**

- [ ] Governance proposal for mainnet deployment
- [ ] Deploy to `safrochain-1`
- [ ] Publish WASM checksums and code ID
- [ ] Safroutine Hub and ecosystem dApp integration

## Phase 5 — Phone verification

**Target: 2027**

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
