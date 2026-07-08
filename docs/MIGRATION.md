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

## MigrateMsg

The actual migrate payload has a single optional field:

```json
{
  "add_reserved_names": ["newbrand"]
}
```

```rust
pub struct MigrateMsg {
    /// Additive-only: extend the reserved name list on upgrade.
    pub add_reserved_names: Option<Vec<String>>,
}
```

`migrate` also bumps the stored `cw2` contract version. In the phone build it
additionally re-keys any legacy `+243…` phone entries to bare digits `243…`
(idempotent). Migration is **additive only** — it never deletes user registrations.

## Migration procedure

```bash
# 1. Build new WASM
docker run --rm -v "$(pwd)":/code cosmwasm/optimizer:0.17.0

# 2. Store new code
safrochaind tx wasm store artifacts/safhandle.wasm ...

# 3. Migrate
safrochaind tx wasm migrate <CONTRACT_ADDR> <NEW_CODE_ID> '<MIGRATE_JSON>' \
  --from admin \
  --chain-id safrochain-1 \
  -y
```

## State compatibility rules

1. **Do not change Map key formats** for `NAMES` (or `PHONES` in the phone build) without a re-keying pass in the `migrate` handler — as done for the legacy `+`→bare-digit phone migration.
2. New struct fields use `Option<T>` with `None` defaults in the migrate handler.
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

Contract version is tracked via `cw2` (`set_contract_version`) as `safrochain:safhandle`.

| Contract version | Code ID (testnet) | Code ID (mainnet) |
| --- | --- | --- |
| v1.0.0 (names only, v1) | see [config/testnet.json](../config/testnet.json) | — (not deployed) |

Update this table after each deployment.

> **v1.0.0 is a fresh deployment, not a migrate.** The pre-v1 build stored a
> `Config` with a `phone_link_fee_usaf` field. Because `#[cw_serde]` denies
> unknown fields, migrating an old instance to the v1 (name-only) code would
> fail to deserialize the stored `Config`. Store a new code ID and instantiate
> a new contract instead of migrating in place.
