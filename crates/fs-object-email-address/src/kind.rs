//! `Email`: the kind of object "e-mail address".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{EmailAddress, EmailProblem};

/// The kind of object "e-mail address". Make one with `Object::<Email>::make("ada@example.org")`.
#[derive(Clone, Copy, Debug)]
pub struct Email;

impl Declared for Email {
    const NAME: &'static str = "email-address";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Sensitive;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for Email {
    type Value = EmailAddress;
    type Problem = EmailProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<EmailAddress, EmailProblem> {
        EmailAddress::parse(raw)
    }

    fn text(value: &EmailAddress) -> String {
        value.as_str().to_owned()
    }
}
