# Anti-Squatting Protections

SafHandle uses economic and policy mechanisms to reduce name and phone squatting without a centralized approval process.

## Economic barriers

| Mechanism | Effect |
| --- | --- |
| **50 SAF name fee** | Raises cost of registering many names |
| **100 SAF phone fee** _(Phase 2)_ | Higher cost for phone namespace |
| **No refund on release** | Squatters cannot recover fees when abandoning names |
| **Governance-adjustable fees** | Community can raise fees if squatting increases |

Fees are not trivially bypassed — exact `usaf` amounts are enforced on every registration.

## Naming policy

| Rule | Anti-squatting effect |
| --- | --- |
| Minimum 3-character labels | Blocks single-letter premium grabs (`a.saf`) |
| Numeric-only labels reserved | Blocks `123.saf`-style grabs |
| Reserved name list | Protects protocol and brand names |
| Character set restrictions | Lowercase ASCII + digits + hyphen only; emails (`@`), stray dots, and non-ASCII / punycode are rejected — prevents homograph / unicode confusion |
| Global uniqueness | One owner per normalized name |

See [NAME_RULES.md](./NAME_RULES.md) for full validation rules.

## Reserved namespace

Governance maintains a reserved list blocking registration of:

- Protocol identifiers (`safrochain`, `safhandle`, `gov`)
- Role names (`admin`, `treasury`, `validator`)
- Infrastructure terms (`api`, `rpc`, `explorer`)

Extensions require a governance proposal — not a single admin key.

## Transfer rules

| Rule | Description |
| --- | --- |
| Owner-initiated only | Only current owner can `transfer_name` |
| No admin seizure | Governance cannot force-transfer names |
| On-chain audit trail | Transfer events recorded with `from` and `to` |

Secondary markets are allowed (owner sells name via `transfer_name`) but Safrochain does not operate an escrow marketplace in Phase 1.

## Rate limiting (implementation recommendation)

The contract spec recommends **optional** per-block registration limits per address:

| Limit | Suggested value |
| --- | --- |
| Names per address | 1 active |
| Phones per address | 1 active |
| Registrations per address per day | 1 (future enhancement) |

v1 enforces one name per address (and one phone per address in the phone build). Daily rate limits may be added in a contract upgrade.

## No grace period (Phase 1)

Released names are immediately available for re-registration. Future phases may add:

- Cooldown period after release
- Renewal fees for long-held names
- Expiration for inactive names

## Phone squatting _(Phase 2)_

When phone linking ships, phone numbers carry a higher fee (100 SAF) and require verification for trusted status. Unverified phones resolve but display warnings — reducing the value of squatting unowned numbers.

## Reporting abuse

Squatting of trademarked names is a social/governance issue, not a contract bug. Affected parties should:

1. Contact the current on-chain owner off-chain
2. Propose governance action to add the name to the reserved list (prevents future re-registration after release)
3. Report to [security@safrochain.com](mailto:security@safrochain.com) for coordinated trademark disputes

## Comparison to other name services

| Approach | SafHandle |
| --- | --- |
| Auction-based (ENS) | Fixed fee (simpler for African market) |
| Free registration | No (invites squatting) |
| Centralized approval | No (permissionless) |
| Premium short names | Future tier via higher governance-set fees |
