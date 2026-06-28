# Security Policy

## Supported versions

Security fixes are applied to the latest release on `main` and the most recent tagged release.

| Version | Supported |
| --- | --- |
| `main` (latest) | Yes |
| Latest tagged release | Yes |
| Older releases | Best effort |

## Reporting a vulnerability

**Do not open a public GitHub issue for security vulnerabilities.**

Report privately so we can investigate and patch before disclosure.

| Channel | Details |
| --- | --- |
| **Email** | [security@safrochain.com](mailto:security@safrochain.com) |
| **Subject** | `[safhandle-contract] Brief description` |
| **PGP** | Available on request |

### What to include

- Description of the vulnerability and impact
- Steps to reproduce or a proof of concept
- Affected contract code ID, address, or commit SHA
- Suggested fix (optional)
- Your contact information for follow-up

### High-priority areas

- Unauthorized name or phone registration (fee bypass, ownership hijack)
- Governance parameter manipulation outside authorized paths
- Resolution returning wrong `addr_safro` addresses
- Phone number enumeration or privacy leaks
- Fee routing to incorrect accounts
- Migration logic that corrupts registry state

## Response timeline

| Stage | Target |
| --- | --- |
| Initial acknowledgment | 2 business days |
| Severity assessment | 5 business days |
| Fix or mitigation plan | 15 business days (critical may be faster) |
| Coordinated disclosure | After patch is available |

## Disclosure policy

- We practice **coordinated disclosure**.
- Credit is given in the advisory and `CHANGELOG.md` when desired.
- Public disclosure should wait until a fix is deployed on-chain, unless the issue is already public.

## Safe harbor

Good-faith security research is welcome when it:

- Does not access data that is not yours
- Does not degrade service for other users
- Does not exploit findings beyond demonstrating impact
- Stops and reports when sensitive user data is discovered

## Dependencies

We monitor dependencies via [Dependabot](.github/dependabot.yml) and CI audits once Rust dependencies are added.
