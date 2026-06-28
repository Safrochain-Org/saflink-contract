# Name Rules

Rules governing short name registration, normalization, and reserved namespaces.

## Supported formats

| User input | Stored key | Valid |
| --- | --- | --- |
| `john` | `john.saf` | Yes |
| `john.saf` | `john.saf` | Yes |
| `JOHN` | `john.saf` | Yes (lowercased) |
| `John.SAF` | `john.saf` | Yes (lowercased) |
| `john.safrochain.com` | — | No |
| `+243899123456` | — | No (use phone flow) |

## Normalization algorithm

1. Trim leading and trailing whitespace.
2. Convert to lowercase ASCII.
3. If the name does not end with `.saf`, append `.saf`.
4. Reject if total length exceeds **64 characters** (including `.saf`).
5. Reject if label before `.saf` is empty.

## Character set

Labels (the part before `.saf`) may contain:

- Lowercase letters `a-z`
- Digits `0-9`
- Hyphens `-` (not at start or end of label)

**Not allowed:** underscores, spaces, unicode, consecutive hyphens, leading/trailing hyphens.

## Length limits

| Constraint | Limit |
| --- | --- |
| Label length (before `.saf`) | 3–32 characters |
| Full normalized name | Max 64 characters |

Minimum 3 characters prevents ultra-short squatting on premium names like `a.saf`.

## Reserved names

The following categories are blocked at registration:

| Category | Examples |
| --- | --- |
| Protocol | `safrochain`, `safro`, `safhandle`, `gov`, `admin` |
| Infrastructure | `validator`, `faucet`, `treasury`, `dev` |
| TLD-like | `www`, `api`, `rpc`, `explorer` |
| Numeric-only | `123`, `000` |

Reserved list is stored in contract config and extendable via governance `UpdateConfig`.

## One name per address (default)

Each `addr_safro` address may hold **one** short name by default. Linking a second name requires releasing the first or a future multi-name premium tier.

## Collision policy

Names are unique globally. First successful `register_name` wins. No grace period for expired names in Phase 1.

## Phone numbers are not names

Inputs starting with `+` followed by digits are routed to the phone registry, not the name registry. See [PHONE_LINKING.md](./PHONE_LINKING.md).

## Validation errors

| Error | Cause |
| --- | --- |
| `InvalidName` | Fails character set or length rules |
| `ReservedName` | Matches reserved list |
| `NameTaken` | Normalized key already registered |

## Examples

```text
Input: "  John  "     → "john.saf"     ✓
Input: "alice"       → "alice.saf"   ✓
Input: "a"           → rejected      ✗ (too short)
Input: "safrochain"  → rejected      ✗ (reserved)
Input: "my-name"     → "my-name.saf" ✓
```
