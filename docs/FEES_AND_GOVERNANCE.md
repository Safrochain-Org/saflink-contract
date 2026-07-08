# Fees and Governance

SafHandle charges fixed fees for registration actions. Fees are paid in `usaf` (6 decimals) and routed to the **dev module wallet**. Amounts are **governance-updatable** without redeploying the contract (via `UpdateConfig`).

## Default fees

| Action | Display | Minimal units (`usaf`) | Config key | Availability |
| --- | --- | --- | --- | --- |
| Register short name | **50 SAF** | `50000000` (`50_000_000`) | `name_registration_fee_usaf` | v1 |
| Link phone number | **100 SAF** | `100000000` (`100_000_000`) | `phone_link_fee_usaf` | Phase 2 (`--features phone`) |

The name fee is set at `instantiate`; `phone_link_fee_usaf` applies only to the phone build. Defaults are mirrored in [config/testnet.json](../config/testnet.json) and [config/mainnet.json](../config/mainnet.json).

## Fee collection

1. User attaches exact fee amount as `Coin` in the execute message.
2. Contract validates `info.funds` matches the configured fee for the action.
3. Contract sends funds to `dev_module_wallet` via `BankMsg::Send`.
4. Registration proceeds only after successful transfer.

**Overpayment and underpayment are rejected.** No change is returned.

## Dev module wallet

| Property | Value |
| --- | --- |
| Purpose | Receives all SafHandle registration revenue |
| Set at | `instantiate` via `dev_module_wallet` |
| Updatable | Yes, via governance `UpdateConfig` |
| Typical holder | Safrochain development fund / module treasury account |

The dev module wallet is **not** the contract itself. It is an external `addr_safro` account controlled by the chain's development module.

## Governance parameters

Governance (via `governance_admin` address) may update:

| Parameter | Type | Description |
| --- | --- | --- |
| `name_registration_fee_usaf` | `Uint128` | Short name fee |
| `phone_link_fee_usaf` | `Uint128` | Phone link fee — _phone build only_ |
| `dev_module_wallet` | `String` | Fee recipient |
| `reserved_names` | `Vec<String>` | Additional blocked names (extended via `MigrateMsg.add_reserved_names`) |

### Governance flow

```mermaid
sequenceDiagram
    participant Community
    participant Gov as Governance
    participant Contract

    Community->>Gov: Submit parameter change proposal
    Gov->>Gov: Voting period
    Gov->>Contract: Execute update_config
    Contract-->>Gov: Config updated
```

### Proposal example (conceptual)

A governance proposal contains a `WasmMsg::Execute` targeting the SafHandle contract:

```json
{
  "update_config": {
    "name_registration_fee_usaf": "75000000"
  }
}
```

If passed, name registration becomes **75 SAF**.

## What governance cannot do

- Seize or reassign a user's registered name without their `transfer_name` action
- Resolve names to arbitrary addresses (no admin override on resolution)
- Bypass fee payment for registrations

## Fee policy rationale

| Fee | Rationale |
| --- | --- |
| 50 SAF (name) | Accessible for individuals; high enough to deter bulk squatting |
| 100 SAF (phone) | Higher bar for scarce phone namespace; covers future verification costs |

## No burn mechanism

Fees are **not burned**. 100% of collected fees go to the dev module wallet. This funds ongoing SafHandle development and Safrochain ecosystem tooling.

## Fee display in wallets

Wallets and the SDK should display fees in **SAF** (human-readable) while submitting `usaf` amounts on-chain:

```text
50 SAF = 50_000_000 usaf
100 SAF = 100_000_000 usaf
```

## Config query

Integrators can read current fees via the `config` query before building execute messages. See [CONTRACT_API.md](./CONTRACT_API.md).
