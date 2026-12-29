//! The golden declaration row of the kind: a weakening (a lower marking, a wider sight, a higher ceiling) turns this red and forces the
//! `VERSION` step of the kind in the same head. Plus the masking the contract promises for a sensitive kind.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_email_address::Email;

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_email_kind() {
    // the kind asks for Read (the owner's consent per record, default no); `declaration_of` stays None until the host
    // read check exists, because fs-object forces None for every masked kind (decision of the security readers).
    assert_eq!(Email::AI_CEILING, AiCeiling::Read);
    assert_eq!(
        declaration_of::<Email>(),
        Declaration::new(Marking::Sensitive, Sight::Owner, AiCeiling::None)
    );
    assert_eq!(Email::VERSION, 1);
    assert_eq!(Email::NAME, "email-address");
}

#[test]
fn a_sensitive_address_is_masked_in_debug() {
    let planned = Object::<Email>::make(id(), "ada@example.org").expect("an address");
    let shown = format!("{:?} {:?}", planned.object, planned);
    assert!(!shown.contains("ada@example.org"), "{shown}");
}

/// The value type is reachable from any made object (`Kind::Value`): its own `Debug` holds no part of the input and no length.
#[test]
fn the_value_type_masks_its_own_debug() {
    let planned = Object::<Email>::make(id(), "ada@example.org").expect("an address");
    let value = planned.object.value();
    let shown = format!("{value:?} {value:#?}");
    assert!(
        !shown.contains("ada") && !shown.contains("example"),
        "{shown}"
    );
    assert_eq!(format!("{value:?}"), "EmailAddress(***)");
}
