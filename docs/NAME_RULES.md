# Name Rules

Rules governing short name registration, normalization, and reserved namespaces.

## Supported formats

| User input | Stored key | Valid |
| --- | --- | --- |
| `john` | `john.saf` | Yes |
| `john.saf` | `john.saf` | Yes |
| `JOHN` | `john.saf` | Yes (lowercased) |
| `John.SAF` | `john.saf` | Yes (lowercased) |
| `john.safrochain.com` | — | No (stray dot) |
| `john@gmail.com` | — | No (email) |
| `café` | — | No (non-ASCII) |
| `+243899123456` | — | No (phone linking is Phase 2, disabled in v1) |

## Normalization algorithm

1. Trim leading and trailing whitespace.
2. Reject if empty.
3. Reject if the input contains `@` (email address) → dedicated `EmailNotAllowed` error.
4. Reject if the input contains any non-ASCII byte (blocks unicode/homoglyph spoofing).
5. Convert to lowercase ASCII.
6. If the name does not end with `.saf`, append `.saf`.
7. Reject if any dot remains in the label after stripping the `.saf` suffix (blocks domain- and email-shaped input like `john.com`).
8. Validate the label character set and length (see below).
9. Reject if total length exceeds **64 characters** (including `.saf`).

## Character set

Labels (the part before `.saf`) may contain:

- Lowercase letters `a-z`
- Digits `0-9`
- Hyphens `-` (not at start or end of label)

**Not allowed:** underscores, spaces, dots (outside the `.saf` suffix), the `@` sign, unicode / non-ASCII, consecutive hyphens, leading/trailing hyphens.

The no-consecutive-hyphen rule also blocks the IDN/punycode ACE prefix `xn--`, so a stored label can never render as a unicode lookalike.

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

Phone linking is a **Phase 2** feature and is **compiled out of the v1 build** (Cargo feature `phone`, off by default). In v1 there is no phone registry: an all-digit input is simply a numeric-only label, which is reserved and therefore rejected. When the `phone` feature is enabled, an all-digit input is auto-routed to the phone registry instead. See [PHONE_LINKING.md](./PHONE_LINKING.md).

## Validation errors

| Error | Cause |
| --- | --- |
| `InvalidName` | Fails character set, dot, non-ASCII, or length rules |
| `EmailNotAllowed` | Input contains `@` (email address) |
| `ReservedName` | Matches reserved list, or is numeric-only |
| `NameTaken` | Normalized key already registered |

## Examples

```text
Input: "  John  "     → "john.saf"     ✓
Input: "alice"       → "alice.saf"   ✓
Input: "a"           → rejected      ✗ (too short)
Input: "safrochain"  → rejected      ✗ (reserved)
Input: "my-name"     → "my-name.saf" ✓
Input: "john@x.com"  → rejected      ✗ (email)
Input: "john.com"    → rejected      ✗ (stray dot)
Input: "café"        → rejected      ✗ (non-ASCII)
```
