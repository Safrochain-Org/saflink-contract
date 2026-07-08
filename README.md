<p align="center">
  <strong>SafHandle Contract</strong><br>
  On-chain short names and phone links for Safrochain
</p>

<p align="center">
  <a href="https://github.com/Safrochain-Org/safhandle-contract/blob/main/LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT">
  </a>
  <a href="https://github.com/Safrochain-Org/safhandle-contract/actions">
    <img src="https://github.com/Safrochain-Org/safhandle-contract/actions/workflows/ci.yml/badge.svg" alt="CI">
  </a>
  <a href="https://safrochain.com">
    <img src="https://img.shields.io/badge/built%20on-Safrochain-6C3CE0" alt="Built on Safrochain">
  </a>
</p>

---

> **Status: v1 implemented and deployed to testnet.** The CosmWasm contract is built, covered by `cw-multi-test` integration tests, and live on `safro-testnet-1`. **v1 registers short names only** — phone linking is a Phase 2 feature compiled out of the shipped wasm (Cargo feature `phone`, off by default).

**SafHandle** lets users send SAF to short names like `john.saf` instead of long `addr_safro1...` addresses. This repository contains the **CosmWasm smart contract**, its tests, and deployment documentation. Phone-number handles are planned for Phase 2.

> **Read the full explanation:** [docs/HOW_IT_WORKS.md](./docs/HOW_IT_WORKS.md)

## Why SafHandle

| Problem | SafHandle solution |
| --- | --- |
| Long, error-prone wallet addresses | Human-readable short names (`john`, `john.saf`) |
| Copy-paste friction in P2P payments | Resolve a name or phone to `addr_safro` in one query |
| No standard name registry on Safrochain | Canonical on-chain registry any wallet or dApp can query |
| Phone-based payments off-chain only | On-chain phone links planned for Phase 2 (see [PHONE_LINKING.md](./docs/PHONE_LINKING.md)) |

## How it works

```text
User registers "john.saf"  →  pays 50 SAF  →  contract stores john.saf → addr_safro1...
Anyone calls get_address  →  contract returns wallet address
```

```mermaid
sequenceDiagram
    participant User as User
    participant Wallet as Wallet
    participant Contract as SafHandle_Contract
    participant Dev as Dev_Module_Wallet

    User->>Wallet: Register john.saf
    Wallet->>Contract: register_name + 50 SAF fee
    Contract->>Dev: Transfer fee
    Contract-->>Wallet: Name registered

    participant App as dApp_or_Wallet
    App->>Contract: get_address(john)
    Contract-->>App: addr_safro1...
```

## Fees

| Action | Default fee | Routing | Availability |
| --- | --- | --- | --- |
| Register short name | **50 SAF** | Dev module wallet | v1 |
| Link phone number | **100 SAF** | Dev module wallet | Phase 2 |

Fees are **governance-updatable**. See [docs/FEES_AND_GOVERNANCE.md](./docs/FEES_AND_GOVERNANCE.md).

## Documentation

| Document | Contents |
| --- | --- |
| [docs/README.md](./docs/README.md) | Documentation index |
| [HOW_IT_WORKS.md](./docs/HOW_IT_WORKS.md) | End-to-end user journey |
| [ARCHITECTURE.md](./docs/ARCHITECTURE.md) | On-chain design and components |
| [CONTRACT_API.md](./docs/CONTRACT_API.md) | Execute and query message specification |
| [NAME_RULES.md](./docs/NAME_RULES.md) | Allowed formats and normalization |
| [FEES_AND_GOVERNANCE.md](./docs/FEES_AND_GOVERNANCE.md) | Fee defaults and governance params |
| [PHONE_LINKING.md](./docs/PHONE_LINKING.md) | On-chain phone links, Phase 2 verification |
| [ANTI_SQUATTING.md](./docs/ANTI_SQUATTING.md) | Squatting protections |
| [STATE_SCHEMA.md](./docs/STATE_SCHEMA.md) | Storage layout for implementers |
| [DEPLOYMENT.md](./docs/DEPLOYMENT.md) | Deployment workflow |
| [MIGRATION.md](./docs/MIGRATION.md) | Contract migration strategy |
| [SECURITY_MODEL.md](./docs/SECURITY_MODEL.md) | Threat model |
| [ROADMAP.md](./docs/ROADMAP.md) | Implementation phases |

## Repository layout

```text
contracts/safhandle/
├── Cargo.toml
├── src/
│   ├── contract.rs     # entry points: instantiate / execute / query / migrate
│   ├── msg.rs          # InstantiateMsg / ExecuteMsg / QueryMsg / MigrateMsg
│   ├── state.rs        # Config, NameRecord, storage Maps/Items
│   ├── error.rs        # ContractError variants
│   ├── validation.rs   # name normalization + hardened validation
│   ├── helpers.rs      # fee assertion helper
│   ├── lib.rs
│   └── bin/schema.rs   # JSON schema generator
├── tests/
│   └── integration.rs  # cw-multi-test coverage
└── schema/             # generated JSON schema (gitignored)
scripts/
└── deploy-testnet.sh   # store + instantiate on testnet
artifacts/
├── safhandle.wasm      # optimized build (gitignored)
└── checksums.txt
config/
├── testnet.json
└── mainnet.json
```

Phone linking code (state, messages, queries, validation) also lives in `src/`
but is compiled out unless built with `--features phone`. See
[PHONE_LINKING.md](./docs/PHONE_LINKING.md).

## Network configuration

| Network | Chain ID | Bech32 prefix | Denom |
| --- | --- | --- | --- |
| Mainnet | `safrochain-1` | `addr_safro` | `usaf` (6 decimals) |
| Testnet | `safro-testnet-1` | `addr_safro` | `usaf` (6 decimals) |

See [config/](./config/) for RPC endpoints and fee defaults.

## Related repositories

| Repository | Description |
| --- | --- |
| [safhandle-sdk](https://github.com/Safrochain-Org/safhandle-sdk) | TypeScript/JavaScript client for wallets and dApps |

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md). Security issues: [SECURITY.md](./SECURITY.md) — do not open public issues for vulnerabilities.

## License

[MIT](./LICENSE) — Copyright (c) 2026 Safrochain
