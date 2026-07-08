use crate::error::ContractError;

pub const NAME_SUFFIX: &str = ".saf";
pub const LABEL_MIN: usize = 3;
pub const LABEL_MAX: usize = 32;
pub const NAME_MAX: usize = 64;

/// Country-code + subscriber digit bounds. Phones are stored as bare digits,
/// without a leading `+`.
#[cfg(feature = "phone")]
pub const PHONE_MIN_DIGITS: usize = 8;
#[cfg(feature = "phone")]
pub const PHONE_MAX_DIGITS: usize = 15;

/// Reserved labels seeded at instantiate. See `docs/NAME_RULES.md`.
pub const DEFAULT_RESERVED: &[&str] = &[
    // Protocol
    "safrochain", "safro", "safhandle", "gov", "admin",
    // Infrastructure
    "validator", "faucet", "treasury", "dev",
    // TLD-like
    "www", "api", "rpc", "explorer",
];

/// Return the label portion of a normalized name (without the `.saf` suffix).
pub fn label_of(normalized: &str) -> &str {
    normalized.strip_suffix(NAME_SUFFIX).unwrap_or(normalized)
}

/// Normalize and structurally validate a short name.
///
/// Steps: trim -> reject email/non-ASCII -> lowercase ASCII -> append `.saf` if
/// missing -> reject stray dots -> validate the label character set and length.
/// Reserved-list membership is checked by the caller against the
/// (governance-updatable) config.
///
/// Hardening (see `docs/NAME_RULES.md`): an `@` anywhere yields a dedicated
/// `EmailNotAllowed` error, non-ASCII input is rejected outright (blocks
/// homoglyph/unicode spoofing), and any dot outside the `.saf` suffix is
/// rejected (blocks domain- and email-shaped input like `john.com`).
pub fn normalize_name(input: &str) -> Result<String, ContractError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ContractError::InvalidName);
    }

    // An `@` means the caller passed an email address (or something shaped like
    // one). Reject with a dedicated, self-explanatory error before anything else.
    if trimmed.contains('@') {
        return Err(ContractError::EmailNotAllowed);
    }

    // Reject any non-ASCII byte. `to_ascii_lowercase` would leave unicode
    // untouched and the charset check below would catch it, but an explicit
    // guard blocks homoglyph/confusable spoofing with a clear failure point.
    if !trimmed.is_ascii() {
        return Err(ContractError::InvalidName);
    }

    let lowered = trimmed.to_ascii_lowercase();
    let label = lowered.strip_suffix(NAME_SUFFIX).unwrap_or(&lowered);

    // After stripping the single allowed `.saf` suffix, no dot may remain.
    // Blocks `john.com`, `a.b.saf`, and other domain/email-shaped input.
    if label.contains('.') {
        return Err(ContractError::InvalidName);
    }

    validate_label(label)?;

    let normalized = format!("{label}{NAME_SUFFIX}");
    if normalized.len() > NAME_MAX {
        return Err(ContractError::InvalidName);
    }
    Ok(normalized)
}

fn validate_label(label: &str) -> Result<(), ContractError> {
    let len = label.len();
    if !(LABEL_MIN..=LABEL_MAX).contains(&len) {
        return Err(ContractError::InvalidName);
    }

    // Numeric-only labels are reserved (blocks `123.saf`, `000.saf`).
    if label.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ContractError::ReservedName);
    }

    let bytes = label.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        let allowed = b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if !allowed {
            return Err(ContractError::InvalidName);
        }
        if b == b'-' {
            // No leading/trailing hyphen, no consecutive hyphens. The
            // no-consecutive-hyphen rule also rejects the IDN/punycode ACE
            // prefix `xn--`, so a label can never render as a unicode lookalike.
            if i == 0 || i == bytes.len() - 1 || bytes[i - 1] == b'-' {
                return Err(ContractError::InvalidName);
            }
        }
    }
    Ok(())
}

/// Validate and normalize a phone number, stored as bare digits (no `+`),
/// e.g. `243899123456` (country code + subscriber).
#[cfg(feature = "phone")]
pub fn validate_phone(input: &str) -> Result<String, ContractError> {
    let digits = input.trim();
    let len = digits.len();
    if !(PHONE_MIN_DIGITS..=PHONE_MAX_DIGITS).contains(&len) {
        return Err(ContractError::InvalidPhone);
    }
    // All digits (so a leading `+` or any separator is rejected); country codes
    // never start with 0.
    if !digits.bytes().all(|b| b.is_ascii_digit()) || digits.starts_with('0') {
        return Err(ContractError::InvalidPhone);
    }
    Ok(digits.to_string())
}

/// A trimmed, all-digit input is routed to the phone registry. Names always
/// contain a non-digit (numeric-only names are reserved), so phone and name
/// inputs never collide.
#[cfg(feature = "phone")]
pub fn looks_like_phone(input: &str) -> bool {
    let trimmed = input.trim();
    !trimmed.is_empty() && trimmed.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_names() {
        assert_eq!(normalize_name("  John  ").unwrap(), "john.saf");
        assert_eq!(normalize_name("alice").unwrap(), "alice.saf");
        assert_eq!(normalize_name("John.SAF").unwrap(), "john.saf");
        assert_eq!(normalize_name("my-name").unwrap(), "my-name.saf");
    }

    #[test]
    fn rejects_bad_names() {
        assert_eq!(normalize_name("a"), Err(ContractError::InvalidName)); // too short
        assert_eq!(normalize_name(""), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("-bad"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("bad-"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("a--b"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("under_score"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("123"), Err(ContractError::ReservedName));
    }

    /// Costaud validation: emails, domains, unicode, and punycode are all
    /// rejected — with a dedicated error for anything email-shaped.
    #[test]
    fn rejects_email_shaped_input() {
        assert_eq!(normalize_name("john@gmail.com"), Err(ContractError::EmailNotAllowed));
        assert_eq!(normalize_name("john@safrochain.com"), Err(ContractError::EmailNotAllowed));
        assert_eq!(normalize_name("a@b"), Err(ContractError::EmailNotAllowed));
        assert_eq!(normalize_name("  bob@x.saf  "), Err(ContractError::EmailNotAllowed));
    }

    #[test]
    fn rejects_domain_and_unicode_input() {
        // Domain-shaped input (stray dots outside the `.saf` suffix).
        assert_eq!(normalize_name("john.com"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("john.safrochain.com"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("a.b.saf"), Err(ContractError::InvalidName));
        // Non-ASCII / homoglyph spoofing.
        assert_eq!(normalize_name("café"), Err(ContractError::InvalidName));
        assert_eq!(normalize_name("аdmin"), Err(ContractError::InvalidName)); // cyrillic 'а'
        assert_eq!(normalize_name("emoji😀name"), Err(ContractError::InvalidName));
        // Punycode ACE prefix (blocked by the no-consecutive-hyphen rule).
        assert_eq!(normalize_name("xn--n3h"), Err(ContractError::InvalidName));
    }

    #[cfg(feature = "phone")]
    #[test]
    fn validates_phones() {
        assert_eq!(validate_phone("243899123456").unwrap(), "243899123456");
        assert_eq!(validate_phone(" 243899123456 ").unwrap(), "243899123456");
        assert_eq!(validate_phone("+243899123456"), Err(ContractError::InvalidPhone)); // '+' rejected
        assert_eq!(validate_phone("243 899"), Err(ContractError::InvalidPhone));
        assert_eq!(validate_phone("123"), Err(ContractError::InvalidPhone)); // too short
        assert_eq!(validate_phone("0123456789"), Err(ContractError::InvalidPhone)); // leading 0
    }

    #[cfg(feature = "phone")]
    #[test]
    fn routes_all_digit_input_to_phone() {
        assert!(looks_like_phone("243899123456"));
        assert!(looks_like_phone("  243899123456 "));
        assert!(!looks_like_phone("+243899123456")); // '+' is not a digit
        assert!(!looks_like_phone("john"));
        assert!(!looks_like_phone(""));
    }
}
