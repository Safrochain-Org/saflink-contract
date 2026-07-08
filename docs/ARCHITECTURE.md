# SafHandle Architecture

SafHandle is a single **CosmWasm smart contract** deployed on Safrochain. In v1 it maintains a **short-name registry**, enforces fees, and exposes governance-updatable configuration. A second **phone registry** ships behind the `phone` Cargo feature (Phase 2, compiled out of the v1 wasm).

## High-level diagram

```mermaid
flowchart TB
    subgraph users [Users]
        Wallet[Wallet_or_dApp]
    end
    subgraph chain [Safrochain]
        Contract[SafHandle_CosmWasm_Registry]
        Gov[Governance_Module]
        DevWallet[Dev_Module_Wallet]
    end
    subgraph future [Phase_2_OffChain]
        PhoneOracle[Phone_Verification_Service]
    end
    Wallet -->|"register_name_50_SAF"| Contract
    Wallet -->|"link_phone_100_SAF"| Contract
    Wallet -->|"get_address"| Contract
    Contract -->|"fee_payout"| DevWallet
    Gov -->|"update_config"| Contract
    PhoneOracle -.->|"mark_verified_later"| Contract
```

## Components

### SafHandle contract

| Responsibility | Details |
| --- | --- |
| Name registry | Map normalized short names to owner addresses |
| Phone registry _(phone feature)_ | Map bare-digit numbers to owner addresses |
| Fee collection | Accept `usaf` fees on registration actions |
| Fee routing | Send collected fees to dev module wallet |
| Governance config | Store updatable fee amounts and admin params |
| Queries | Resolve a name (or phone, in the phone build) to `addr_safro` |

### Governance module

Safrochain on-chain governance can update:

- `name_registration_fee_usaf` (default: 50,000,000)
- `phone_link_fee_usaf` (default: 100,000,000) — _phone feature only_
- `dev_module_wallet` address
- Reserved name list extensions

Governance executes `UpdateConfig` via authorized proposal — not callable by arbitrary users.

### Dev module wallet

All registration fees flow to a single **dev module wallet** account configured at instantiate. This account is controlled by the Safrochain development fund / module treasury.

| Fee type | Default | Recipient | Availability |
| --- | --- | --- | --- |
| Name registration | 50 SAF | Dev module wallet | v1 |
| Phone link | 100 SAF | Dev module wallet | Phase 2 |

### SDK layer (separate repo)

The [safhandle-sdk](https://github.com/Safrochain-Org/safhandle-sdk) wraps contract queries and executes for wallets and dApps. It is not part of this contract repository but consumes the same message schema.

### Phone linking & verification (Phase 2)

Phone linking is not in v1. When the `phone` feature is enabled, links are stored on-chain with `verified: false`, and an off-chain verification service submits `MarkPhoneVerified` after OTP/SMS proof. See [PHONE_LINKING.md](./PHONE_LINKING.md).

## Data flow: name registration

```mermaid
sequenceDiagram
    participant User
    participant Wallet
    participant Contract
    participant DevWallet

    User->>Wallet: Request john.saf
    Wallet->>Contract: Execute register_name
    Note over Contract: Validate name, check availability
    Contract->>DevWallet: BankMsg Send 50 SAF
    Contract->>Contract: Store NAMES[john.saf]
    Contract-->>Wallet: Success + attributes
    Wallet-->>User: Registered
```

## Data flow: resolution

```mermaid
sequenceDiagram
    participant App
    participant Contract

    App->>Contract: Query get_address(john)
    Note over Contract: Normalize to john.saf
    Contract-->>App: addr_safro1...
```

## Deployment topology

| Environment | Chain ID | Contract |
| --- | --- | --- |
| Testnet | `safro-testnet-1` | One SafHandle instance per network |
| Mainnet | `safrochain-1` | One SafHandle instance per network |

Contract address is recorded in [config/testnet.json](../config/testnet.json) and [config/mainnet.json](../config/mainnet.json) after deployment.

## Technology stack

| Layer | Technology |
| --- | --- |
| Smart contract | CosmWasm 2.1.x, Rust 2021 |
| Storage | `cw-storage-plus` Maps and Items |
| Testing | `cw-multi-test` integration tests |
| Deployment | Shell scripts + `safrochaind` CLI |
| Client SDK | TypeScript, `@cosmjs/cosmwasm-stargate` |

## Extensibility

Future extensions (not in Phase 1):

- Subdomain delegation (`pay.john.saf`)
- Name expiration and renewal
- Multi-sig ownership for organizations
- Cross-chain name resolution via IBC (research)

See [ROADMAP.md](./ROADMAP.md).
