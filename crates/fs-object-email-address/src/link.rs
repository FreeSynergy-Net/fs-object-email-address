//! The `mailto:` link of an address (RFC 6068).
//!
//! Pattern: Value object method – the link is derived from the checked value only, never from raw input: the local part is
//! percent-encoded except the unreserved characters, the domain is the ASCII (punycode) form, so the link is plain ASCII.

use std::fmt::Write as _;

use crate::EmailAddress;

impl EmailAddress {
    /// The `mailto:` link for this address (RFC 6068): `mailto:` + the local part percent-encoded (every byte except `A-Z a-z 0-9 - . _ ~`) + `@` + the ASCII domain.
    ///
    /// # Panics
    /// Never for a made value: the check guarantees exactly one `@` in the ASCII form.
    #[must_use]
    pub fn mailto(&self) -> String {
        let (local, domain) = self
            .ascii()
            .rsplit_once('@')
            .expect("a checked address has an @");
        let mut link = String::from("mailto:");
        for byte in local.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                link.push(char::from(byte));
            } else {
                let _ = write!(link, "%{byte:02X}");
            }
        }
        link.push('@');
        link.push_str(domain);
        link
    }
}
