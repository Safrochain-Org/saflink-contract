# State Schema

Storage layout for the SafHandle CosmWasm contract. Uses `cw-storage-plus` primitives.

## Overview

```text
CONFIG          Item<Config>
NAMES           Map<String, NameRecord>     key: normalized name (e.g. "john.saf")
PHONES          Map<String, PhoneRecord>      key: E.164 phone (e.g. "+243899123456")
OWNER_NAMES     Map<String, String>           key: owner address → normalized name
OWNER_PHONES    Map<String, String>           key: owner address → E.164 phone
VERIFIERS       Map<String, bool>             key: verifier address (Phase 2)
```

## Config (Item)

```rust
pub struct Config {
    pub native_denom: String,
    pub name_registration_fee_usaf: Uint128,
    pub phone_link_fee_usaf: Uint128,
    pub dev_module_wallet: Addr,
    pub governance_admin: Addr,
    pub reserved_names: Vec<String>,
}
```

| Key | Storage key string |
| --- | --- |
| `CONFIG` | `"config"` |

## NameRecord (Map)

```rust
pub struct NameRecord {
    pub owner: Addr,
    pub registered_at_height: u64,
    pub registered_at_time: u64,
}
```

| Key | Storage key string |
| --- | --- |
| `NAMES` | `"names"` |
| Map key | Normalized name, e.g. `"john.saf"` |

## PhoneRecord (Map)

```rust
pub struct PhoneRecord {
    pub owner: Addr,
    pub verified: bool,
    pub registered_at_height: u64,
    pub registered_at_time: u64,
    pub verified_at_time: Option<u64>,
}
```

| Key | Storage key string |
| --- | --- |
| `PHONES` | `"phones"` |
| Map key | E.164 string, e.g. `"+243899123456"` |

## Owner reverse indexes

Enable "one name per address" and "one phone per address" enforcement.

| Map | Key | Value |
| --- | --- | --- |
| `OWNER_NAMES` | `addr_safro1...` | `"john.saf"` |
| `OWNER_PHONES` | `addr_safro1...` | `"+243899123456"` |

## Verifiers (Phase 2)

```rust
// VERIFIERS: Map<&str, bool>
// key: verifier contract or admin address
// value: true if authorized to call mark_phone_verified
```

## State transitions

### register_name

1. Validate name, check `NAMES` does not contain key
2. Check `OWNER_NAMES` does not have entry for sender
3. Insert `NAMES[name] = NameRecord { owner: sender, ... }`
4. Insert `OWNER_NAMES[sender] = name`

### link_phone

1. Validate phone, check `PHONES` does not contain key
2. Check `OWNER_PHONES` does not have entry for sender
3. Insert `PHONES[phone] = PhoneRecord { owner: sender, verified: false, ... }`
4. Insert `OWNER_PHONES[sender] = phone`

### release_name

1. Verify sender is owner in `NAMES[name]`
2. Remove `NAMES[name]`
3. Remove `OWNER_NAMES[sender]`

### transfer_name

1. Verify sender is owner
2. Update `NAMES[name].owner` to `new_owner`
3. Remove `OWNER_NAMES[sender]`
4. Insert `OWNER_NAMES[new_owner] = name`

## Migration considerations

New fields should be added with `Option<T>` defaults in `MigrateMsg` handlers. See [MIGRATION.md](./MIGRATION.md).

## Query indexing

No custom indexes beyond Maps. Resolution is O(1) lookup by normalized key.
