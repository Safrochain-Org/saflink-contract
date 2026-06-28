# Contributing to SafHandle Contract

Thank you for helping build human-friendly payments on Safrochain. This guide explains how to contribute to the CosmWasm registry specification and, later, the contract implementation.

## TL;DR

1. Fork the repo and branch from `main`.
2. Run `npm run verify` locally (documentation and repo checks).
3. Open a Pull Request with a clear summary and test plan.
4. CI must pass; a maintainer reviews; squash-merge on approval.

## What we welcome

| Contribution | Examples |
| --- | --- |
| **Specification** | Contract API clarifications, state schema updates |
| **Documentation** | Architecture notes, deployment guides, examples |
| **Contract code** | CosmWasm implementation (once development phase begins) |
| **Tests** | Unit and integration tests with `cw-multi-test` |
| **Deployment** | Scripts for testnet and mainnet rollout |
| **Security** | Threat model improvements, input validation |

## Prerequisites

- Node.js 20+ (see [`.nvmrc`](./.nvmrc)) for doc verification scripts
- Rust 1.75+ (future, for contract implementation)
- `wasm32-unknown-unknown` target (future)
- Git

## Setup

```bash
git clone https://github.com/<your-fork>/safhandle-contract.git
cd safhandle-contract
nvm use
npm install
npm run verify
```

## Branching and commits

- Branch off `main`.
- Use prefixes: `feat/`, `fix/`, `docs/`, `chore/`, `test/`, `ci/`, `spec/`.
- One logical change per branch.

We use **Conventional Commits**:

```text
type(scope): short description
```

| Type | When to use |
| --- | --- |
| `feat` | New contract message or behavior |
| `fix` | Bug fix |
| `docs` | Documentation only |
| `spec` | Specification change (may affect SDK) |
| `test` | Tests only |
| `chore` | Tooling, deps, CI |

## Pull requests

- Fill out the PR template completely.
- Link related issues when applicable.
- For specification changes, note impact on [safhandle-sdk](https://github.com/Safrochain-Org/safhandle-sdk).
- Ensure `npm run verify` passes before requesting review.

## Contract conventions (implementation phase)

When Rust code is added, follow existing Safrochain CosmWasm patterns:

- `cosmwasm-std = "=2.1.4"`, `cw-storage-plus = "2.0"`
- Module layout: `contract.rs`, `msg.rs`, `state.rs`, `error.rs`
- Amount fields suffixed with `_usaf`
- Bech32 prefix: `addr_safro`

## Code of conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md). Be respectful and constructive.

## Questions

Open a [Discussion](https://github.com/Safrochain-Org/safhandle-contract/discussions) or issue with the `question` label.
