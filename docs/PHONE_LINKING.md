# Phone Linking

> **⚠️ Not in v1.** Phone linking is deferred to **Phase 2** and is **compiled out of the v1 build**. It lives behind the Cargo feature `phone` (off by default); the shipped v1 wasm exposes no `LinkPhone` / `ReleasePhone` / `MarkPhoneVerified` messages, no `ResolvePhone` / `PhoneRecord` queries, and no phone state. Build with `--features phone` to enable the flows described below. This document is the Phase 2 design reference.

When enabled, SafHandle links phone numbers to `addr_safro` wallet addresses. Numbers are stored as **bare digits (no leading `+`)**. Mobile-number **verification** is layered on later via an off-chain service.

## Overview

| Stage | Capability |
| --- | --- |
| **Phone feature** (`--features phone`) | Register, resolve, transfer, release phone links on-chain (`verified: false`) |
| **Verification** (later) | Off-chain OTP/SMS verification; on-chain `verified` flag via `mark_phone_verified` |

## Phone number format

Numbers are stored as **bare digits** — the contract rejects `+`, spaces, and separators:

| Rule | Example |
| --- | --- |
| Digits only, no leading `+` | `243899123456` (not `+243899123456`) |
| Country code + subscriber number | `243` (DRC) + `899123456` |
| 8–15 digits, no leading `0` | `243899123456` |

Invalid formats return `InvalidPhone` at registration. (A legacy `+`-prefixed key is re-keyed to bare digits by `migrate`.)

## Registration flow

```mermaid
sequenceDiagram
    participant User
    participant Wallet
    participant Contract
    participant DevWallet

    User->>Wallet: Link 243899123456
    Wallet->>Contract: link_phone + 100 SAF
    Contract->>DevWallet: Transfer fee
    Contract->>Contract: Store phone, verified=false
    Contract-->>Wallet: Success
```

1. User submits `link_phone` with a bare-digit number.
2. User pays **100 SAF** fee.
3. Contract stores `243899123456 → addr_safro` with `verified: false`.
4. Resolution returns the address immediately.

## Resolution behavior

| `verified` | Resolution | Wallet UX (recommended) |
| --- | --- | --- |
| `false` | Returns address | Show warning: "Phone not verified" |
| `true` | Returns address | Show checkmark: "Verified phone" |
| Not found | Error | Prompt user to check number |

Wallets **may** allow sending to unverified phones but should surface the verification status clearly.

## Verification flow (Phase 2)

Phase 2 adds an off-chain verification pipeline:

```mermaid
sequenceDiagram
    participant User
    participant SDK
    participant Verifier as Verification_Service
    participant Contract

    User->>SDK: Request OTP
    SDK->>Verifier: Send OTP to phone
    User->>SDK: Enter OTP code
    SDK->>Verifier: Submit code
    Verifier->>Verifier: Validate OTP
    Verifier->>Contract: mark_phone_verified
    Contract-->>SDK: verified=true
```

### Verification service responsibilities

- Send OTP via SMS or carrier API
- Validate user-submitted code
- Submit authorized `mark_phone_verified` message to contract
- Never store phone numbers on-chain beyond the bare-digit key already registered

### Authorization model

Only addresses on an **allowlist** (set via governance) may call `mark_phone_verified`:

- Dedicated verifier CosmWasm contract
- Or governance module account

## Privacy considerations

| Data | On-chain | Off-chain |
| --- | --- | --- |
| Phone number (bare digits) | Yes (as registry key) | Verification logs (minimized) |
| OTP codes | Never | Verifier service (ephemeral) |
| Wallet address | Yes | — |

Phone numbers on a public chain are visible to anyone. Users should be informed before linking. Future research: hashed phone keys with ZK proof of ownership.

## One phone per address

Each address may link **one** phone number. Re-linking requires `release_phone` first.

## Collision policy

Each phone number is globally unique in the registry. First successful `link_phone` wins.

## SDK integration

See [safhandle-sdk PHONE_VERIFICATION.md](https://github.com/Safrochain-Org/safhandle-sdk/blob/main/docs/PHONE_VERIFICATION.md) for client-side integration guidance.

## Related

- [CONTRACT_API.md](./CONTRACT_API.md) — `link_phone`, `mark_phone_verified`
- [FEES_AND_GOVERNANCE.md](./FEES_AND_GOVERNANCE.md) — 100 SAF phone fee
- [SECURITY_MODEL.md](./SECURITY_MODEL.md) — phone privacy threats
