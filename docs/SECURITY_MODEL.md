# Security Model

Threat model and mitigations for the SafHandle on-chain registry.

## Assets

| Asset | Sensitivity |
| --- | --- |
| Name → address mappings | High (wrong mapping = lost funds) |
| Phone → address mappings _(Phase 2)_ | High |
| Fee routing configuration | Medium (misrouting diverts revenue) |
| Reserved name list | Low |
| User phone numbers (on-chain) _(Phase 2)_ | Medium (public visibility) |

## Threat actors

| Actor | Goal |
| --- | --- |
| Squatter | Register valuable names cheaply |
| Phisher | Register name similar to legitimate user |
| Attacker | Hijack name via exploit |
| Malicious governance | Change fees or wallet routing |
| Verifier compromise (Phase 2) | Mark unowned phones as verified |

## Mitigations

### Registration integrity

| Threat | Mitigation |
| --- | --- |
| Fee bypass | Strict `info.funds` validation (exact amount, single denom) |
| Name squatting | Registration fee, min length, reserved + numeric-only blocks |
| Homograph / email spoofing | Lowercase-ASCII-only charset; `@` (email), stray dots, non-ASCII/unicode, and punycode `xn--` all rejected |
| Double registration | Map uniqueness checks |
| Invalid addresses | Bech32 validation on `addr_safro` prefix |

### Resolution integrity

| Threat | Mitigation |
| --- | --- |
| Wrong address returned | Deterministic Map lookup only; no admin override |
| Cache poisoning (SDK) | SDK should not cache indefinitely; re-query before send |

### Governance risks

| Threat | Mitigation |
| --- | --- |
| Fee increase without community consent | On-chain governance voting |
| Dev wallet redirect | `UpdateConfig` only via `governance_admin` |
| Forced name transfer | Not implemented — owner-only transfer |

### Phone privacy (Phase 2)

| Threat | Mitigation |
| --- | --- |
| Phone enumeration | Public chain — users informed at registration |
| Unverified phone phishing | Wallets show `verified` status |
| OTP interception (Phase 2) | Short-lived codes, rate limits on verifier |

## Trust assumptions

1. **Safrochain consensus** is honest majority.
2. **CosmWasm sandbox** correctly isolates contract execution.
3. **Governance** reflects community intent.
4. **Wallets** display resolved addresses for user confirmation before send.
5. **Phase 2 verifier** is operated securely by Safrochain or trusted partner.

## Out of scope

- Wallet UI spoofing (client-side issue)
- Social engineering ("send to my name" scams)
- SMS delivery failures in Phase 2

## Audit plan

| Phase | Action |
| --- | --- |
| Pre-testnet | Internal review + `cw-multi-test` coverage |
| Pre-mainnet | Third-party CosmWasm audit recommended |
| Post-mainnet | Bug bounty via [security@safrochain.com](mailto:security@safrochain.com) |

## Incident response

1. Pause new registrations via governance fee spike (if needed)
2. Patch via migration
3. Coordinate disclosure per [SECURITY.md](../SECURITY.md)

## Reporting

**Do not open a public GitHub issue for security vulnerabilities.**

Email [security@safrochain.com](mailto:security@safrochain.com) with `[safhandle-contract]` in the subject.
