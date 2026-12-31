//! Rows of the `mailto:` link (RFC 6068): the link comes from the checked value, so a refused text has no link.

use fs_core_objects::{Object, ObjectId};
use fs_object_email_address::Email;

fn id() -> ObjectId {
    ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn link(text: &str) -> String {
    Object::<Email>::make(id(), text)
        .expect("a valid address")
        .object
        .value()
        .mailto()
}

#[test]
fn a_plain_address_gives_a_plain_link() {
    assert_eq!(link("ada@example.org"), "mailto:ada@example.org");
}

#[test]
fn the_local_part_is_percent_encoded_except_unreserved() {
    assert_eq!(link("a+b@example.org"), "mailto:a%2Bb@example.org");
    assert_eq!(
        link("a.b-c_d~e@example.org"),
        "mailto:a.b-c_d~e@example.org"
    );
    assert_eq!(link("o'neil@example.org"), "mailto:o%27neil@example.org");
}

#[test]
fn an_international_domain_is_in_punycode() {
    assert_eq!(
        link("ada@bücher.example"),
        "mailto:ada@xn--bcher-kva.example"
    );
}
