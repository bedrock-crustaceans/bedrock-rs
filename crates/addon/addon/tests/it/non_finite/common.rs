//! What the audits of single documents and of stacks share: the numbers they put in, and the
//! codes a family tells a replaced number with.

/// The numbers no double holds, each with a twin of the other sign: a document that holds
/// the number is written differently for the two.
pub fn numbers() -> Vec<(&'static str, String, &'static str)> {
    vec![
        ("1e999", "1e999".to_owned(), "-1e999"),
        ("-1e999", "-1e999".to_owned(), "1e999"),
        ("400 digits", "1234567890".repeat(40), "-1e999"),
    ]
}

/// The codes a family reports a replaced number with (`ClampedValue` is the client
/// block's; every other family's is `InvalidValue`).
pub const CLAMP_CODES: &[&str] = &["core/invalid_value", "core/clamped_value"];
