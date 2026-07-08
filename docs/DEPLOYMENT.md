# Deployment Guide

Deployment workflow for the SafHandle CosmWasm contract on Safrochain testnet and mainnet. A working testnet script lives at [scripts/deploy-testnet.sh](../scripts/deploy-testnet.sh) (store + instantiate). The `deployment/` layout below is the target structure for the fuller mainnet tooling.

## Prerequisites

| Tool | Version |
| --- | --- |
| `safrochaind` | Latest release |
| Rust + `wasm32-unknown-unknown` | 1.75+ |
| `docker` | For CosmWasm optimizer (recommended) |

## Repository layout (target)

```text
deployment/
├── deploy.sh              # Orchestrator: preflight → store → instantiate → verify
├── migrate.sh             # Contract migration
├── verify.sh              # Post-deploy smoke tests
├── lib/
│   ├── common.sh          # load_env, logging, state helpers
│   ├── preflight.sh       # Chain connectivity, balance checks
│   ├── store-code.sh      # wasm store-code tx
│   └── instantiate.sh     # InstantiateMsg builder
├── .env.testnet.example
├── .env.mainnet.example
└── state/
    ├── testnet.json       # code_id, contract_address (gitignored)
    └── mainnet.json
```

## Environment variables

Copy the example file for your target network:

```bash
cp deployment/.env.testnet.example deployment/.env.testnet
```

| Variable | Description |
| --- | --- |
| `CHAIN_ID` | `safro-testnet-1` or `safrochain-1` |
| `RPC` | Node RPC endpoint |
| `KEY_NAME` | `safrochaind` key name |
| `WASM_PATH` | Path to optimized `.wasm` |
| `WASM_SHA256` | Expected checksum |
| `DEV_MODULE_WALLET` | Fee recipient address |
| `GOVERNANCE_ADMIN` | Governance module account |
| `GAS_PRICES` | e.g. `0.025usaf` (testnet) |

## Build WASM (future)

```bash
# Optimizer (recommended). Use 0.17.0+ (Rust 1.86): older tags ship Rust
# 1.78/1.81 which cannot build cosmwasm-std 2.3.x's edition2024 dependencies.
docker run --rm -v "$(pwd)":/code \
  cosmwasm/optimizer:0.17.0

# Output: artifacts/safhandle.wasm + artifacts/checksums.txt
```

## Deploy steps

### 1. Preflight

- Confirm `safrochaind` connectivity
- Verify deployer has sufficient `usaf` for gas + instantiate
- Validate WASM checksum matches `checksums.txt`

### 2. Store code

```bash
safrochaind tx wasm store artifacts/safhandle.wasm \
  --from deployer \
  --chain-id safro-testnet-1 \
  --gas auto \
  --gas-adjustment 1.3 \
  -y
```

Record `code_id` in `deployment/state/testnet.json`.

### 3. Instantiate

```json
{
  "native_denom": "usaf",
  "name_registration_fee_usaf": "50000000",
  "dev_module_wallet": "addr_safro1...",
  "governance_admin": "addr_safro1..."
}
```

> v1 instantiate takes **no** `phone_link_fee_usaf` — `#[cw_serde]` denies unknown fields, so passing it fails. Add it back only when deploying a wasm built with `--features phone`.

```bash
safrochaind tx wasm instantiate <CODE_ID> '<INSTANTIATE_JSON>' \
  --label "safhandle-registry-v1" \
  --admin <MIGRATION_ADMIN> \
  --from deployer \
  --chain-id safro-testnet-1 \
  -y
```

Record `contract_address` in `deployment/state/testnet.json` and [config/testnet.json](../config/testnet.json).

### 4. Verify

```bash
safrochaind query wasm contract-state smart <CONTRACT> '{"config":{}}'
```

## Mainnet checklist

- [ ] Testnet deployment verified for 2+ weeks
- [ ] WASM checksum published in release notes
- [ ] `dev_module_wallet` confirmed with governance
- [ ] Migration admin is governance module account
- [ ] Manual confirmation prompt (`Type DEPLOY`) in deploy script
- [ ] Contract address updated in SDK config

## Network reference

| Network | Chain ID | Config |
| --- | --- | --- |
| Testnet | `safro-testnet-1` | [config/testnet.json](../config/testnet.json) |
| Mainnet | `safrochain-1` | [config/mainnet.json](../config/mainnet.json) |

## Related

- [MIGRATION.md](./MIGRATION.md) — upgrading deployed contracts
- [ARCHITECTURE.md](./ARCHITECTURE.md) — system overview
