# fs-object-email-address

The e-mail address as a value kind of the object contract (`fs-core-objects`): the practical rule of the HTML valid e-mail address, with international domains. The crate brings the kind `Email`, its value type `EmailAddress` and its refusal `EmailProblem`. An object is made only through the contract: `Object::<Email>::make("ada@example.org")`.

The kind declares: marking `Sensitive` (masked in `Debug`, plans and errors), sight owner only, no AI access. A weakening is a breaking change of the kind (the golden row in `tests/declaration.rs`).

The crate depends on `fs-core-objects` only. It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.
