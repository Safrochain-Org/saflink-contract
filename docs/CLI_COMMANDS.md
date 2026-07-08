# CLI Commands Guide — SafHandle

This guide covers the **full lifecycle** of a SafHandle handle from the terminal with
`safrochaind`: from **attaching** a name or phone number, to **querying** it, through to
**releasing** the attachment.

> There are two families of commands:
>
> - `safrochaind tx wasm execute …` → **transactions** that change state (attach, transfer, release). Signed, cost gas, sometimes fees.
> - `safrochaind query wasm contract-state smart …` → **read-only queries**. Free, no signature.

Full message reference: [CONTRACT_API.md](./CONTRACT_API.md).

> **⚠️ Phone = Phase 2.** The **v1 wasm handles names only**. Every phone command in this guide (`link_phone`, `release_phone`, `mark_phone_verified`, `resolve_phone`, `phone_record`) exists only in a `--features phone` build — a v1 contract **rejects** them. They are kept here as a Phase 2 reference. Numbers are stored as **bare digits, without `+`** (e.g. `243899123456`).

---

## Table of contents

1. [Prerequisites](#1-prerequisites)
2. [Environment variables](#2-environment-variables)
3. [Lifecycle at a glance](#3-lifecycle-at-a-glance)
4. [Step 1 — Attach a name (`register_name`)](#4-step-1--attach-a-name-register_name)
5. [Step 2 — Attach a phone (`link_phone`)](#5-step-2--attach-a-phone-link_phone)
6. [Step 3 — Query (the queries)](#6-step-3--query-the-queries)
7. [Step 4 — Transfer a name (`transfer_name`)](#7-step-4--transfer-a-name-transfer_name)
8. [Step 5 — Release an attachment (`release_*`)](#8-step-5--release-an-attachment-release_)
9. [Governance commands](#9-governance-commands)
10. [Summary table](#10-summary-table)
11. [Error codes](#11-error-codes)

---

## 1. Prerequisites

| Item                  | Value (testnet)                               |
| --------------------- | --------------------------------------------- |
| Binary                | `safrochaind` (latest version)                |
| Chain ID              | `safro-testnet-1`                             |
| RPC                   | `https://rpc.testnet.safrochain.com`          |
| Native denom          | `usaf` (6 decimals → 1 SAF = 1 000 000 usaf)  |
| Address prefix        | `addr_safro`                                  |
| Gas price             | `0.025usaf`                                   |
| Name registration fee | **50 SAF** = `50000000usaf`                   |
| Phone linking fee     | **100 SAF** = `100000000usaf` _(Phase 2)_     |

You need:

- a **key** in the keyring (`safrochaind keys add my-key` or `keys list`);
- enough `usaf` for gas **and** fees;
- the **contract address** of the deployed SafHandle contract (see [config/testnet.json](../config/testnet.json), `contractAddress` field).

---

## 2. Environment variables

To keep the commands short, export these variables once per session:

```bash
export CHAIN_ID="safro-testnet-1"
export NODE="https://rpc.testnet.safrochain.com"
export CONTRACT="addr_safro1..."      # deployed SafHandle contract address
export KEY="my-key"                    # key name in the keyring

# Common flags for all transactions
export TXFLAGS="--chain-id $CHAIN_ID --node $NODE \
  --gas auto --gas-adjustment 1.4 --gas-prices 0.025usaf \
  -y -o json"

# Common flags for all queries
export QFLAGS="--node $NODE -o json"
```

> Tip: append `| jq` to `query` commands for readable JSON output.

---

## 3. Lifecycle at a glance

```text
        ┌──────────────────────────────────────────────────────────┐
        │                       ATTACH (tx)                        │
        │  register_name  (50 SAF)   │   link_phone  (100 SAF)     │
        └───────────────┬───────────────────────┬──────────────────┘
                        │                        │
                        ▼                        ▼
        ┌──────────────────────────────────────────────────────────┐
        │                      LOOKUP (query)                      │
        │  get_address · resolve_name · resolve_phone              │
        │  name_record · phone_record · handles · config           │
        └───────────────┬───────────────────────┬──────────────────┘
                        │                        │
              (optional) transfer_name           │
                        │                        │
                        ▼                        ▼
        ┌──────────────────────────────────────────────────────────┐
        │                      RELEASE (tx)                        │
        │  release_name              │   release_phone             │
        └──────────────────────────────────────────────────────────┘
```

---

## 4. Step 1 — Attach a name (`register_name`)

Registers a short, human-readable name for the sender's address.

```bash
safrochaind tx wasm execute $CONTRACT \
  '{"register_name":{"name":"john.saf"}}' \
  --amount 50000000usaf \
  --from $KEY \
  $TXFLAGS
```

| Parameter  | Details                                                                     |
| ---------- | --------------------------------------------------------------------------- |
| `name`     | Short name, normalized by the contract (see [NAME_RULES.md](./NAME_RULES.md)) |
| `--amount` | Exactly `50000000usaf` (the contract requires the exact amount)             |

**Normalization**: `John` → `john.saf`, the `.saf` extension is appended if absent,
lowercased, label of 3 to 32 characters (`a-z`, `0-9`, `-`). Emails (`@`), stray dots,
and non-ASCII/unicode characters are rejected.

**Possible errors**: `NameTaken`, `InvalidName`, `EmailNotAllowed`, `ReservedName`, `InsufficientFee`.

---

## 5. Step 2 — Attach a phone (`link_phone`) — _Phase 2_

> Available only in a `--features phone` build. A v1 contract rejects this message.

Links a number in **bare digits (without `+`)** to the sender's address.

```bash
safrochaind tx wasm execute $CONTRACT \
  '{"link_phone":{"phone":"243899123456"}}' \
  --amount 100000000usaf \
  --from $KEY \
  $TXFLAGS
```

| Parameter  | Details                                                       |
| ---------- | ------------------------------------------------------------- |
| `phone`    | Bare digits: country code + number, 8–15 digits, no `+` or leading `0` |
| `--amount` | Exactly `100000000usaf`                                       |

> The number is stored with `verified: false`. OTP verification is a later step
> (see [`mark_phone_verified`](#9-governance-commands)). Resolution works immediately;
> wallets may show a "not verified" warning.

**Possible errors**: `PhoneTaken`, `InvalidPhone`, `InsufficientFee`.

---

## 6. Step 3 — Query (the queries)

All of these commands are **free** and **read-only**.

### 6.1 `get_address` — universal resolution

In v1, resolves a **name**. In the `--features phone` build, a **fully numeric** input
(bare digits, without `+`) is detected and resolved against the phone registry.

```bash
# By name (v1)
safrochaind query wasm contract-state smart $CONTRACT \
  '{"get_address":{"input":"john"}}' $QFLAGS

# By phone (Phase 2 only — bare digits)
safrochaind query wasm contract-state smart $CONTRACT \
  '{"get_address":{"input":"243899123456"}}' $QFLAGS
```

Response (v1):

```json
{
  "address": "addr_safro1...",
  "record_type": "name",
  "normalized_key": "john.saf"
}
```

The `verified` field exists only in the phone build: for a phone, `record_type` is
`"phone"` and `verified` is `true`/`false`. In v1, a numeric input is a numeric-only
label, therefore reserved → error.

### 6.2 `resolve_name` — resolve by name only

```bash
safrochaind query wasm contract-state smart $CONTRACT \
  '{"resolve_name":{"name":"john.saf"}}' $QFLAGS
```

### 6.3 `resolve_phone` — resolve by phone only _(Phase 2)_

```bash
safrochaind query wasm contract-state smart $CONTRACT \
  '{"resolve_phone":{"phone":"243899123456"}}' $QFLAGS
```

### 6.4 `name_record` — full record of a name

Returns the owner and the registration block height.

```bash
safrochaind query wasm contract-state smart $CONTRACT \
  '{"name_record":{"name":"john.saf"}}' $QFLAGS
```

### 6.5 `phone_record` — full record of a phone _(Phase 2)_

Returns the owner and the verification status.

```bash
safrochaind query wasm contract-state smart $CONTRACT \
  '{"phone_record":{"phone":"243899123456"}}' $QFLAGS
```

### 6.6 `handles` — reverse lookup (by address)

Returns the name held by an address (and the phone in the phone build). **Never fails**:
missing handles come back as `null`.

```bash
safrochaind query wasm contract-state smart $CONTRACT \
  '{"handles":{"address":"addr_safro1..."}}' $QFLAGS
```

Response (v1):

```json
{ "name": "john.saf" }
```

In the phone build, the response also includes `"phone": "243899123456"`.

### 6.7 `config` — contract configuration

Current fees, denom, governance admin.

```bash
safrochaind query wasm contract-state smart $CONTRACT \
  '{"config":{}}' $QFLAGS
```

---

## 7. Step 4 — Transfer a name (`transfer_name`)

Transfers ownership of a name to a new address. **Only the current owner** can call it.
No fee (gas only).

```bash
safrochaind tx wasm execute $CONTRACT \
  '{"transfer_name":{"name":"john.saf","new_owner":"addr_safro1carol..."}}' \
  --from $KEY \
  $TXFLAGS
```

After the transfer, only the new owner can re-link, transfer, or release the name.

---

## 8. Step 5 — Release an attachment (`release_*`)

End of the lifecycle: the name/phone is released. **Only the owner** can call it.
No fee (gas only), and **registration fees are not refunded**.

### 8.1 `release_name` — release a name

Burns ownership and returns the name to circulation (re-registrable by anyone).

```bash
safrochaind tx wasm execute $CONTRACT \
  '{"release_name":{"name":"john.saf"}}' \
  --from $KEY \
  $TXFLAGS
```

### 8.2 `release_phone` — unlink a phone _(Phase 2)_

Removes the number's link.

```bash
safrochaind tx wasm execute $CONTRACT \
  '{"release_phone":{"phone":"243899123456"}}' \
  --from $KEY \
  $TXFLAGS
```

> Post-release check: re-run `get_address` — you should get a `NotFound` error, and
> `handles` should return `null` for that handle type.

---

## 9. Governance commands

Restricted to the `governance_admin` address (or the authorized verifier for OTP).

### 9.1 `update_config` — update fees / wallet

All fields are optional; omitted ones keep their value.

```bash
# v1 (name only)
safrochaind tx wasm execute $CONTRACT \
  '{"update_config":{"name_registration_fee_usaf":"50000000","dev_module_wallet":"addr_safro1..."}}' \
  --from $KEY \
  $TXFLAGS
```

> `phone_link_fee_usaf` is accepted only in the `--features phone` build.

### 9.2 `mark_phone_verified` — mark a phone verified _(Phase 2)_

After off-chain OTP proof. Callable by the authorized verifier contract or governance.

```bash
safrochaind tx wasm execute $CONTRACT \
  '{"mark_phone_verified":{"phone":"243899123456"}}' \
  --from $KEY \
  $TXFLAGS
```

---

## 10. Summary table

| Phase      | Message               | Type  | Fee      | Who can call            | Availability |
| ---------- | --------------------- | ----- | -------- | ----------------------- | ------------ |
| Attach     | `register_name`       | tx    | 50 SAF   | Anyone                  | v1           |
| Attach     | `link_phone`          | tx    | 100 SAF  | Anyone                  | Phase 2      |
| Query      | `get_address`         | query | —        | Anyone                  | v1           |
| Query      | `resolve_name`        | query | —        | Anyone                  | v1           |
| Query      | `resolve_phone`       | query | —        | Anyone                  | Phase 2      |
| Query      | `name_record`         | query | —        | Anyone                  | v1           |
| Query      | `phone_record`        | query | —        | Anyone                  | Phase 2      |
| Query      | `handles`             | query | —        | Anyone                  | v1           |
| Query      | `config`              | query | —        | Anyone                  | v1           |
| Manage     | `transfer_name`       | tx    | gas only | Owner                   | v1           |
| Release    | `release_name`        | tx    | gas only | Owner                   | v1           |
| Release    | `release_phone`       | tx    | gas only | Owner                   | Phase 2      |
| Governance | `update_config`       | tx    | gas only | `governance_admin`      | v1           |
| Governance | `mark_phone_verified` | tx    | gas only | Verifier / governance   | Phase 2      |

---

## 11. Error codes

| Error             | Cause                                                            | Applies to                                |
| ----------------- | --------------------------------------------------------------- | ----------------------------------------- |
| `NameTaken`       | Name already registered                                         | `register_name`                           |
| `InvalidName`     | Invalid character set / length                                  | `register_name`                           |
| `EmailNotAllowed` | Input containing `@` (email)                                    | `register_name`                           |
| `ReservedName`    | Reserved name (`safrochain`, `admin`, …) or numeric-only        | `register_name`                           |
| `PhoneTaken`      | Phone already linked _(Phase 2)_                                | `link_phone`                              |
| `InvalidPhone`    | Invalid bare digits (`+`, leading `0`, length) _(Phase 2)_      | `link_phone`                              |
| `InsufficientFee` | `--amount` differs from the exact fee                           | `register_name`, `link_phone`             |
| `NotFound`        | Handle does not exist                                           | resolvers, records                        |
| `Unauthorized`    | Caller is not owner / not admin                                 | `transfer_name`, `release_*`, governance  |

---

## See also

- [CONTRACT_API.md](./CONTRACT_API.md) — full message reference
- [NAME_RULES.md](./NAME_RULES.md) — normalization and reserved names
- [PHONE_LINKING.md](./PHONE_LINKING.md) — phone linking details
- [DEPLOYMENT.md](./DEPLOYMENT.md) — deployment and retrieving the contract address
- [HOW_IT_WORKS.md](./HOW_IT_WORKS.md) — overview of how it works
