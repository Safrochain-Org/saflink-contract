# Contract Migration

Strategy for upgrading the SafHandle contract after initial deployment without losing registry data.

## Migration admin

At instantiate, set `--admin` to the **governance module account** or a dedicated migration multisig. This enables `wasm migrate` on the same contract address.

| Network | Recommended admin |
| --- | --- |
| Testnet | Deployer or governance module |
| Mainnet | Governance module account only |

## When to migrate vs redeploy

| Scenario | Approach |
| --- | --- |
| Bug fix in logic | `wasm migrate` same address |
| Storage schema change | `MigrateMsg` handler |
| Breaking API change | New contract + optional state export (last resort) |

**Prefer migration** to preserve the canonical contract address used by wallets and the SDK.

## MigrateMsg (specification)

```json
{
  "migrate": {
    "add_reserved_names": ["newbrand"],
    "set_verifier": {
      "address": "addr_safro1...",
      "authorized": true
    }
  }
}
```

Migration messages should be **additive only** — never delete user registrations.

## Migration procedure

```bash
# 1. Build new WASM
docker run --rm -v "$(pwd)":/code cosmwasm/optimizer:0.16.0

# 2. Store new code
safrochaind tx wasm store artifacts/safhandle.wasm ...

# 3. Migrate
safrochaind tx wasm migrate <CONTRACT_ADDR> <NEW_CODE_ID> '<MIGRATE_JSON>' \
  --from admin \
  --chain-id safrochain-1 \
  -y
```

## State compatibility rules

1. **Never change Map key formats** for `NAMES` or `PHONES`.
2. New struct fields use `Option<T>` with `None` defaults in migrate handler.
3. Run integration tests against migrated state before mainnet.
4. Publish migration notes in `CHANGELOG.md` and GitHub Release.

## Rollback

CosmWasm migration is **one-way**. Rollback requires:

1. Deploy previous WASM code ID
2. Migrate back with a compatible `MigrateMsg` (only if backward compatible)
3. Or restore from chain halt (extreme)

Test migrations thoroughly on testnet first.

## Governance proposal template

Mainnet migrations should go through governance:

1. **Title:** SafHandle Contract Migration v1.x → v1.y
2. **Description:** Summary of changes, audit link, testnet code ID
3. **Messages:** `WasmMsg::Migrate` with new code ID and migrate payload
4. **Voting period:** Standard governance parameters

## Versioning

| Contract version | Code ID (testnet) | Code ID (mainnet) |
| --- | --- | --- |
| v0.0.0-spec | — | — (not deployed) |

Update this table after each deployment.
