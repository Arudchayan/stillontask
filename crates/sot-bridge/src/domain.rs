//! Shape validation for reported domains.
//!
//! The extension computes a registrable domain (eTLD+1) with the Public Suffix
//! List before sending it. The bridge cannot verify eTLD+1 without shipping a
//! PSL, so it enforces the printable shape instead: two or more lowercase ASCII
//! LDH labels (or punycode `xn--...` labels), at most 253 characters, with a
//! non-numeric top-level label.

use crate::error::DomainError;

/// Maximum total domain length (RFC 1035).
pub const MAX_DOMAIN_LEN: usize = 253;
/// Maximum length of a single label.
pub const MAX_LABEL_LEN: usize = 63;

/// Validates a domain string that is about to go on the wire.
///
/// Accepted: `example.com`, `bbc.co.uk`, `xn--bcher-kva.example` (lowercase).
/// Rejected: empty strings, single labels (`localhost`, `intranet`), IP
/// literals (`192.168.1.1`), trailing/leading dots, empty labels, uppercase
/// ASCII, spaces, control characters, schemes, slashes, ports and any other
/// URL syntax.
pub fn validate_domain(domain: &str) -> Result<(), DomainError> {
    if domain.is_empty() {
        return Err(DomainError::Empty);
    }
    if domain.len() > MAX_DOMAIN_LEN {
        return Err(DomainError::TooLong);
    }
    if !domain.contains('.') {
        return Err(DomainError::NoDot);
    }

    let mut last_label = "";
    for label in domain.split('.') {
        validate_label(label)?;
        last_label = label;
    }

    // `contains('.')` plus non-empty labels means there are at least two labels.
    if last_label.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DomainError::NumericTld);
    }
    if last_label.len() < 2 {
        return Err(DomainError::ShortTld);
    }
    Ok(())
}

fn validate_label(label: &str) -> Result<(), DomainError> {
    if label.is_empty() {
        return Err(DomainError::EmptyLabel);
    }
    if label.len() > MAX_LABEL_LEN {
        return Err(DomainError::LabelTooLong);
    }
    let bytes = label.as_bytes();
    if bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
        return Err(DomainError::BadHyphen);
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
    {
        return Err(DomainError::InvalidChar);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_registrable_looking_domains() {
        for domain in [
            "example.com",
            "bbc.co.uk",
            "a.co",
            "xn--bcher-kva.example",
            "sub.domain.example.org",
            "really-long-label-0123456789012345678901234567890123456789012.com",
            "123.example",
            "my-site.io",
        ] {
            assert_eq!(validate_domain(domain), Ok(()), "should accept {domain}");
        }
    }

    #[test]
    fn accepts_names_at_the_length_limits() {
        // 63 + 1 + 63 + 1 + 63 + 1 + 58 + 1 + 2 = 253 characters.
        let label63 = "a".repeat(63);
        let label58 = "b".repeat(58);
        let exact = format!("{label63}.{label63}.{label63}.{label58}.co");
        assert_eq!(exact.len(), MAX_DOMAIN_LEN);
        assert_eq!(validate_domain(&exact), Ok(()));
    }

    #[test]
    fn rejects_empty_single_label_and_ip_literals() {
        assert_eq!(validate_domain(""), Err(DomainError::Empty));
        assert_eq!(validate_domain("localhost"), Err(DomainError::NoDot));
        assert_eq!(validate_domain("intranet"), Err(DomainError::NoDot));
        // IPv4: numeric top-level label.
        assert_eq!(validate_domain("192.168.1.1"), Err(DomainError::NumericTld));
        assert_eq!(validate_domain("127.0.0.1"), Err(DomainError::NumericTld));
        // IPv6: no dot at all, or colons/brackets which are not LDH.
        assert_eq!(validate_domain("::1"), Err(DomainError::NoDot));
        assert_eq!(validate_domain("[::1]"), Err(DomainError::NoDot));
        assert_eq!(
            validate_domain("::ffff:192.0.2.1"),
            Err(DomainError::InvalidChar)
        );
        assert_eq!(
            validate_domain("2001:db8::1.example"),
            Err(DomainError::InvalidChar)
        );
    }

    #[test]
    fn rejects_url_syntax_and_whitespace() {
        for (domain, expected) in [
            ("https://example.com", DomainError::InvalidChar),
            ("example.com/", DomainError::InvalidChar),
            ("example.com/path", DomainError::InvalidChar),
            ("example.com?q=1", DomainError::InvalidChar),
            ("example.com:443", DomainError::InvalidChar),
            ("user@example.com", DomainError::InvalidChar),
            ("example .com", DomainError::InvalidChar),
            (" example.com", DomainError::InvalidChar),
            ("example.com\n", DomainError::InvalidChar),
            ("exam\u{0}ple.com", DomainError::InvalidChar),
            ("exämple.com", DomainError::InvalidChar),
            ("EXAMPLE.COM", DomainError::InvalidChar),
            ("example.COM", DomainError::InvalidChar),
            ("under_score.com", DomainError::InvalidChar),
        ] {
            assert_eq!(validate_domain(domain), Err(expected), "for {domain:?}");
        }
    }

    #[test]
    fn rejects_bad_dots_hyphens_and_lengths() {
        // Leading/trailing dot and empty labels.
        assert_eq!(
            validate_domain(".example.com"),
            Err(DomainError::EmptyLabel)
        );
        assert_eq!(
            validate_domain("example.com."),
            Err(DomainError::EmptyLabel)
        );
        assert_eq!(
            validate_domain("example..com"),
            Err(DomainError::EmptyLabel)
        );
        assert_eq!(validate_domain("."), Err(DomainError::EmptyLabel));

        // Hyphens at label edges.
        assert_eq!(validate_domain("-example.com"), Err(DomainError::BadHyphen));
        assert_eq!(validate_domain("example-.com"), Err(DomainError::BadHyphen));
        assert_eq!(validate_domain("example.-com"), Err(DomainError::BadHyphen));
        assert_eq!(validate_domain("ex-ample.com"), Ok(()));

        // Label length 64.
        let label64 = "a".repeat(64);
        assert_eq!(
            validate_domain(&format!("{label64}.com")),
            Err(DomainError::LabelTooLong)
        );

        // Total length 254: one character over the RFC 1035 limit.
        let label63 = "a".repeat(63);
        let tail = "b".repeat(59);
        let too_long = format!("{label63}.{label63}.{label63}.{tail}.co");
        assert_eq!(too_long.len(), MAX_DOMAIN_LEN + 1);
        assert_eq!(validate_domain(&too_long), Err(DomainError::TooLong));

        // One-character TLD and punycode-looking garbage.
        assert_eq!(validate_domain("example.c"), Err(DomainError::ShortTld));
        assert_eq!(validate_domain("example.xn--"), Err(DomainError::BadHyphen));
        assert_eq!(validate_domain("example.xn--p1ai"), Ok(()));
    }
}
