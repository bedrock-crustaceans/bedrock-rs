//! A version written back: the model holds the version, not its spelling, and writes it in
//! full as a string.

use bedrock_addon_core::version::FormatVersionInput;
use bedrock_addon_test_support::json::strict as json;

#[test]
fn a_format_version_is_written_in_full_whatever_its_spelling() {
    let written = |text: &str| {
        FormatVersionInput::from_json(&json(text))
            .unwrap()
            .version
            .unwrap()
            .to_string()
    };
    for (spelling, full) in [
        (r#""1.21.130""#, "1.21.130"),
        // A string with leading zeros is no version (the game's regex rejects it); the
        // array's numbers are the JSON reader's, which reads `01` as 1.
        ("[01, 021, 0130]", "1.21.130"),
        // An element above 65 535 is truncated to 16 bits.
        ("[1, 21, 65666]", "1.21.130"),
        // A short string and the array form.
        (r#""1.26""#, "1.26.0"),
        ("[1, 26, 0]", "1.26.0"),
    ] {
        assert_eq!(written(spelling), full, "{spelling}");
    }
}
