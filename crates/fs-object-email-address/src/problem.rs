//! `EmailProblem`: why typed text is not an e-mail address.
//!
//! Pattern: Value object – a plain code, compared by value. The code words are the names of the variants (the shared cases name them).
//! No `Deserialize`: it is not a stored form.

/// Why typed text is not an e-mail address; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EmailProblem {
    /// Nothing typed.
    Empty,
    /// An address needs an `@`.
    MissingAt,
    /// More than one `@`.
    ManyAt,
    /// Nothing before the `@`.
    EmptyLocal,
    /// Nothing after the `@`.
    EmptyDomain,
    /// A character that may not stand before the `@`.
    LocalCharacter,
    /// The part before the `@` is longer than 64 characters.
    LocalTooLong,
    /// The domain is not a valid host name.
    BadDomain,
    /// The domain has no dot.
    DomainWithoutDot,
    /// The whole address is longer than 254 characters.
    AddressTooLong,
}

impl EmailProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::MissingAt => "MissingAt",
            Self::ManyAt => "ManyAt",
            Self::EmptyLocal => "EmptyLocal",
            Self::EmptyDomain => "EmptyDomain",
            Self::LocalCharacter => "LocalCharacter",
            Self::LocalTooLong => "LocalTooLong",
            Self::BadDomain => "BadDomain",
            Self::DomainWithoutDot => "DomainWithoutDot",
            Self::AddressTooLong => "AddressTooLong",
        }
    }
}

impl std::fmt::Display for EmailProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for EmailProblem {}
