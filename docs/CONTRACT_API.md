# Contract API Reference

Message definitions for the SafHandle CosmWasm contract. Types use `cosmwasm-schema` (`#[cw_serde]`). Amounts are in `usaf` (6 decimal places).

## InstantiateMsg

```json
{
  "native_denom": "usaf",
  "name_registration_fee_usaf": "50000000",
  "phone_link_fee_usaf": "100000000",
  "dev_module_wallet": "addr_safro1...",
  "governance_admin": "addr_safro1..."
}
```

| Field | Type | Description |
| --- | --- | --- |
| `native_denom` | `String` | Fee denom, typically `usaf` |
| `name_registration_fee_usaf` | `Uint128` | Default 50 SAF |
| `phone_link_fee_usaf` | `Uint128` | Default 100 SAF |
| `dev_module_wallet` | `String` | Recipient of all registration fees |
| `governance_admin` | `String` | Address authorized for config updates (governance module account) |

## ExecuteMsg

### RegisterName

Register a short name for the sender.

```json
{
  "register_name": {
    "name": "john.saf"
  }
}
```

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | `String` | Yes | Short name (normalized by contract) |

**Funds:** Exactly `name_registration_fee_usaf` of `native_denom`.

**Errors:** `NameTaken`, `InvalidName`, `ReservedName`, `InsufficientFee`.

---

### LinkPhone

Link an E.164 phone number to the sender's address.

```json
{
  "link_phone": {
    "phone": "+243899123456"
  }
}
```

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `phone` | `String` | Yes | E.164 format (`+` prefix) |

**Funds:** Exactly `phone_link_fee_usaf` of `native_denom`.

**State:** `verified: false` until Phase 2 attestation.

**Errors:** `PhoneTaken`, `InvalidPhone`, `InsufficientFee`.

---

### TransferName

Transfer name ownership to a new address. Only the current owner may call.

```json
{
  "transfer_name": {
    "name": "john.saf",
    "new_owner": "addr_safro1..."
  }
}
```

---

### ReleaseName

Burn ownership and free the name for re-registration. Only the owner may call.

```json
{
  "release_name": {
    "name": "john.saf"
  }
}
```

---

### ReleasePhone

Remove a phone link. Only the owner may call.

```json
{
  "release_phone": {
    "phone": "+243899123456"
  }
}
```

---

### UpdateConfig (governance only)

Update fee parameters and wallet routing. Callable only by `governance_admin`.

```json
{
  "update_config": {
    "name_registration_fee_usaf": "50000000",
    "phone_link_fee_usaf": "100000000",
    "dev_module_wallet": "addr_safro1..."
  }
}
```

All fields are optional; omitted fields retain current values.

---

### MarkPhoneVerified (Phase 2)

Mark a phone as verified after off-chain OTP proof. Callable only by authorized verifier contract or governance.

```json
{
  "mark_phone_verified": {
    "phone": "+243899123456"
  }
}
```

## QueryMsg

### GetAddress

Resolve a short name or phone number.

```json
{
  "get_address": {
    "input": "john"
  }
}
```

**Response:**

```json
{
  "address": "addr_safro1...",
  "record_type": "name",
  "normalized_key": "john.saf",
  "verified": null
}
```

For phone records, `record_type` is `"phone"` and `verified` is `true` or `false`.

**Errors:** `NotFound`.

---

### ResolveName

Lookup by normalized name only.

```json
{
  "resolve_name": {
    "name": "john.saf"
  }
}
```

---

### ResolvePhone

Lookup by E.164 phone.

```json
{
  "resolve_phone": {
    "phone": "+243899123456"
  }
}
```

---

### Config

Return current contract configuration.

```json
{
  "config": {}
}
```

---

### NameRecord

Return full record for a name including owner and registration height.

```json
{
  "name_record": {
    "name": "john.saf"
  }
}
```

---

### PhoneRecord

Return full record for a phone including owner and verification status.

```json
{
  "phone_record": {
    "phone": "+243899123456"
  }
}
```

## Events (attributes)

| Action | Key attributes |
| --- | --- |
| `register_name` | `name`, `owner`, `fee_usaf` |
| `link_phone` | `phone`, `owner`, `fee_usaf`, `verified=false` |
| `transfer_name` | `name`, `from`, `to` |
| `update_config` | `updated_by` |

## SDK mapping

See [safhandle-sdk API reference](https://github.com/Safrochain-Org/safhandle-sdk/blob/main/docs/API_REFERENCE.md) for TypeScript client methods that wrap these messages.
