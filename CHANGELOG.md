# Changelog

Version = tag.

## Unreleased

- Added (AI-assisted by Claude Sonnet 5.5): `EmailAddress::mailto()`: the `mailto:` link of a checked address (RFC 6068, local part percent-encoded, ASCII domain); the display form is `as_str()` (canonical, domain in Unicode), rows in `tests/link.rs`.

## 0.1.0

- Added (AI-written, Claude Sonnet 5.5): the value kind `Email` of the object contract (`fs-core-objects` 0.11.0): the check of the practical HTML rule for an e-mail address with international domains, the value type `EmailAddress` (Unicode and ASCII form) and the refusal `EmailProblem`. Declared: marking `Sensitive`, sight owner only, AI ceiling Read with the owner's consent per record (the effective declaration stays none until the host read check); the golden declaration row pins it.
- The shared accept and refuse cases are kept as data (`tests/data/cases.toml`, the file `email` of the kernel's `check-cases`), so the crate has no kernel dependency.
- The value type has a masked `Debug` (`{:?}` holds no part of the address and no length); its checker (`parse`) is crate-private, so the only public way in is the contract (`Object::<Email>::make`); a text over 1024 bytes is refused as `AddressTooLong` before any work (IDNA never sees a megabyte).
