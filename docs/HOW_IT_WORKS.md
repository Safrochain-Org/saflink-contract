# How SafHandle Works

SafHandle is a **short-name registry** on Safrochain (phone linking is a Phase 2 add-on). Users register human-readable identifiers that resolve to `addr_safro` wallet addresses. Any wallet, dApp, or block explorer can query the registry without trusting a centralized server.

## The problem

Cosmos-style addresses like `addr_safro1abc...xyz` are:

- Hard to remember and easy to mistype
- Impractical for P2P payments, tontines, or merchant checkout
- Not friendly for users coming from Mobile Money or traditional banking

## The solution

Register a short name on-chain. Send SAF to `john.saf` instead of a 50+ character address. (Phone-number handles arrive in Phase 2.)

## Step-by-step flow

### 1. Register a short name

Alice wants `john.saf` linked to her wallet `addr_safro1alice...`.

1. Alice opens a SafHandle-enabled wallet or dApp.
2. She submits `register_name` with the normalized name `john.saf`.
3. She attaches **50 SAF** (50,000,000 `usaf`) as the registration fee.
4. The contract stores `john.saf → addr_safro1alice...` and sends the fee to the **dev module wallet**.

### 2. Resolve a name

Bob wants to pay Alice. He types `john` in his wallet send form.

1. The wallet calls `get_address({ input: "john" })` on the SafHandle contract.
2. The contract normalizes `john` to `john.saf`, looks up the record, and returns `addr_safro1alice...`.
3. Bob confirms and sends SAF to the resolved address.

### 3. Link a phone number _(Phase 2 — not in v1)_

Phone linking ships behind the `phone` Cargo feature and is compiled out of the v1 wasm. When enabled, Alice wants recipients to send to `243899123456`.

1. Alice submits `link_phone` with the bare-digit number `243899123456` (no `+`).
2. She attaches **100 SAF** (100,000,000 `usaf`) as the phone link fee.
3. The contract stores the link with `verified: false` (verification is a later phase).
4. Resolution works immediately; unverified phones may show a warning in wallets.

### 4. Transfer ownership

Alice sells or gifts `john.saf` to Carol.

1. Alice submits `transfer_name` with the new owner `addr_safro1carol...`.
2. The contract updates the owner. Carol can now re-link or release the name.

## Resolution rules

| Input | Normalized key | Example output |
| --- | --- | --- |
| `john` | `john.saf` | Owner's `addr_safro` address |
| `john.saf` | `john.saf` | Owner's `addr_safro` address |
| `243899123456` _(Phase 2)_ | `243899123456` | Linked `addr_safro` address |

In the phone build, phone inputs are **bare digits** (country code + subscriber, no leading `+` or `0`). See [NAME_RULES.md](./NAME_RULES.md) for the full name validation rules (lowercase, alphanumeric + hyphen, no emails/unicode).

## Who uses SafHandle

| Actor | Usage |
| --- | --- |
| **Wallets** | Resolve names in send flows; register on behalf of users |
| **dApps** (Safroutine Hub, etc.) | Display `@john.saf` profiles; accept name-based payments |
| **Explorers** | Show reverse lookup from address to registered names |
| **SDK integrators** | Use [safhandle-sdk](https://github.com/Safrochain-Org/safhandle-sdk) for typed clients |

## What SafHandle is not

- Not a DNS replacement — names are Safrochain-specific
- Not a phone carrier — verification is deferred to Phase 2 off-chain oracle
- Not a payment router — it only resolves identifiers to addresses

## Next steps

- [ARCHITECTURE.md](./ARCHITECTURE.md) — system design
- [CONTRACT_API.md](./CONTRACT_API.md) — message reference
- [FEES_AND_GOVERNANCE.md](./FEES_AND_GOVERNANCE.md) — fee details
