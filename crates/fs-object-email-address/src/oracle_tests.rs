//! Unit rows (the checker is crate-private): the oracle: the shared accept/refuse cases (`tests/data/cases.toml`, the file `email` of the kernel's `check-cases`, kept here as data so that
//! the kind crate has no kernel dependency) through this crate: the canonical text, the ASCII form and the refusal code word of every case,
//! (The same rows through the object contract are in `tests/oracle.rs`.)
//!
//! Pattern: Oracle test (shared accept/refuse cases as data).

use crate::EmailAddress;

struct Case {
    input: String,
    accept: bool,
    canonical: Option<String>,
    ascii: Option<String>,
    reason: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = include_str!("../tests/data/cases.toml");
    let table: toml::Table = text.parse().unwrap();
    let get = |t: &toml::Table, k: &str| t.get(k).and_then(|v| v.as_str()).map(str::to_owned);
    table["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let c = c.as_table().unwrap();
            Case {
                input: get(c, "input").unwrap(),
                accept: get(c, "verdict").unwrap() == "accept",
                canonical: get(c, "canonical"),
                ascii: get(c, "canonical_ascii"),
                reason: get(c, "reason"),
            }
        })
        .collect()
}

#[test]
fn the_kind_answers_every_shared_case() {
    let all = cases();
    assert!(all.len() >= 29, "the cases are whole: {}", all.len());
    for c in all {
        match EmailAddress::parse(&c.input) {
            Ok(v) => {
                assert!(c.accept, "accepted but the case refuses: {:?}", c.input);
                assert_eq!(Some(v.as_str()), c.canonical.as_deref(), "{:?}", c.input);
                assert_eq!(Some(v.ascii()), c.ascii.as_deref(), "{:?}", c.input);
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "refused ({p}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(Some(p.word()), c.reason.as_deref(), "{:?}", c.input);
            }
        }
    }
}

#[test]
fn the_stored_form_round_trips() {
    for c in cases().into_iter().filter(|c| c.accept) {
        let once = EmailAddress::parse(&c.input).unwrap();
        let again = EmailAddress::parse(once.as_str()).unwrap();
        assert_eq!(once, again, "{:?}", c.input);
        assert_eq!(once.as_str(), again.as_str(), "{:?}", c.input);
    }
}

#[test]
fn a_megabyte_of_input_is_refused_at_once_as_too_long() {
    let huge = format!("a@{}.example", "b".repeat(1_000_000));
    let began = std::time::Instant::now();
    assert_eq!(
        EmailAddress::parse(&huge).unwrap_err(),
        crate::EmailProblem::AddressTooLong
    );
    assert!(
        began.elapsed() < std::time::Duration::from_millis(200),
        "the bound comes before the domain work"
    );
    let spaced = format!("{}a@b.example", " ".repeat(1_000_000));
    assert_eq!(
        EmailAddress::parse(&spaced).unwrap_err(),
        crate::EmailProblem::AddressTooLong
    );
}
