//! `EmailAddress`: the practical rule of the HTML "valid e-mail address", with international domains.
//!
//! Pattern: Value object – the local part follows the HTML rule (atext characters, dots inside), the domain is a host name with at
//! least one dot, labels of 1 to 63 letters, digits or hyphens, not starting or ending with a hyphen. A Unicode domain is accepted and
//! mapped as IDNA does (lower case, look-alike forms folded, invisible characters dropped): `as_str` holds it in Unicode, `ascii` in
//! punycode, both the same for every spelling of one domain. The shared cases (`tests/data/cases.toml`) pin every accept and refuse.

use crate::EmailProblem;

/// A valid e-mail address. Two are equal when the part before the `@` is the same and the domain is the same domain.
#[derive(Clone)]
pub struct EmailAddress {
    text: String,
    ascii: String,
}

/// Masked: an address is personal data, so `{:?}` shows the kind and a fixed mask, never a part of the address or its length.
impl std::fmt::Debug for EmailAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EmailAddress(***)")
    }
}

impl PartialEq for EmailAddress {
    fn eq(&self, other: &Self) -> bool {
        self.ascii == other.ascii
    }
}

impl Eq for EmailAddress {}

impl std::hash::Hash for EmailAddress {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.ascii.hash(state);
    }
}

/// The longest raw text (before trimming) that is looked at: a valid address is at most 254 characters, a Unicode domain and some
/// spaces around it fit in four times that.
const RAW_LIMIT: usize = 1024;

fn atext(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~-".contains(c)
}

fn local_ok(local: &str) -> Result<(), EmailProblem> {
    if local.is_empty() {
        return Err(EmailProblem::EmptyLocal);
    }
    if local.chars().count() > 64 {
        return Err(EmailProblem::LocalTooLong);
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err(EmailProblem::LocalCharacter);
    }
    if local.chars().any(|c| c != '.' && !atext(c)) {
        return Err(EmailProblem::LocalCharacter);
    }
    Ok(())
}

fn label_ok(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn domain_ascii(domain: &str) -> Result<String, EmailProblem> {
    if domain.is_empty() {
        return Err(EmailProblem::EmptyDomain);
    }
    let ascii = idna::domain_to_ascii(domain).map_err(|_| EmailProblem::BadDomain)?;
    if ascii.len() > 253 || !ascii.split('.').all(label_ok) {
        return Err(EmailProblem::BadDomain);
    }
    if !ascii.contains('.') {
        return Err(EmailProblem::DomainWithoutDot);
    }
    Ok(ascii)
}

impl EmailAddress {
    /// From what was typed (spaces around it do not matter). Crate-private: a value comes into the world only through the contract
    /// (`Object::<Email>::make`), never bare.
    ///
    /// # Errors
    /// The first rule the text breaks; a text over 1024 bytes is `AddressTooLong` before any other work.
    pub(crate) fn parse(typed: &str) -> Result<Self, EmailProblem> {
        // bound the work first: no address is longer than this, and the domain work (IDNA) must not run on a megabyte
        if typed.len() > RAW_LIMIT {
            return Err(EmailProblem::AddressTooLong);
        }
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(EmailProblem::Empty);
        }
        let mut parts = typed.split('@');
        let (Some(local), Some(domain), rest) = (parts.next(), parts.next(), parts.next()) else {
            return Err(EmailProblem::MissingAt);
        };
        if rest.is_some() {
            return Err(EmailProblem::ManyAt);
        }
        local_ok(local)?;
        let ascii_domain = domain_ascii(domain)?;
        let ascii = format!("{local}@{ascii_domain}");
        if ascii.len() > 254 {
            return Err(EmailProblem::AddressTooLong);
        }
        let (unicode, _) = idna::domain_to_unicode(&ascii_domain);
        Ok(Self {
            text: format!("{local}@{unicode}"),
            ascii,
        })
    }

    /// The canonical text to store and compare (the domain in Unicode).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The address with the domain in ASCII (`user@xn--bcher-kva.example`).
    #[must_use]
    pub fn ascii(&self) -> &str {
        &self.ascii
    }
}
