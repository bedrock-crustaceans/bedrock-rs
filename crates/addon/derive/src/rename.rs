//! The case rules of `rename_all`.
//!
//! A rule turns a Rust identifier (`snake_case` for a field, `PascalCase` for a variant) into
//! the JSON name of its member. Only the rules the add-on documents use are here; any other is
//! refused by the parser as an unknown rule.

/// A `rename_all` rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RenameRule {
    /// `foo_bar` -> `fooBar`
    CamelCase,
    /// `FooBar` -> `foo_bar`
    SnakeCase,
    /// `foo_bar` -> `foobar`
    Lowercase,
    /// `foo_bar` -> `FOOBAR`
    Uppercase,
}

impl RenameRule {
    /// The rule a `rename_all = ".."` string names, if it is one.
    pub(crate) fn parse(rule: &str) -> Option<Self> {
        match rule {
            "camelCase" => Some(Self::CamelCase),
            "snake_case" => Some(Self::SnakeCase),
            "lowercase" => Some(Self::Lowercase),
            "UPPERCASE" => Some(Self::Uppercase),
            _ => None,
        }
    }

    /// The JSON name of the identifier `input` under this rule.
    pub(crate) fn apply(self, input: &str) -> String {
        let words = split_into_words(input);
        match self {
            Self::CamelCase => camel_case(&words),
            Self::SnakeCase => join(&words, "_", str::to_lowercase),
            Self::Lowercase => join(&words, "", str::to_lowercase),
            Self::Uppercase => join(&words, "", str::to_uppercase),
        }
    }
}

fn join(words: &[String], separator: &str, case: fn(&str) -> String) -> String {
    words
        .iter()
        .map(|word| case(word))
        .collect::<Vec<_>>()
        .join(separator)
}

/// The first word in lowercase, each later one with its first letter in uppercase and the rest
/// in lowercase.
fn camel_case(words: &[String]) -> String {
    let mut out = String::new();
    for (index, word) in words.iter().enumerate() {
        let lower = word.to_lowercase();
        if index == 0 {
            out.push_str(&lower);
            continue;
        }
        let mut chars = lower.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// Splits an identifier into words at `_`, `-` and white space, at a lowercase letter or digit
/// followed by an uppercase one (`fooBar`), and before the last capital of a run followed by a
/// lowercase letter (`HTTPServer`).
fn split_into_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '_' || c == '-' || c.is_whitespace() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        if c.is_uppercase()
            && let Some(prev) = current.chars().last()
        {
            let next_is_lower = chars.peek().is_some_and(|next| next.is_lowercase());
            if prev.is_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_uppercase() && next_is_lower)
            {
                words.push(std::mem::take(&mut current));
            }
        }
        current.push(c);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_split_at_separators_and_case_boundaries() {
        assert_eq!(split_into_words("foo__bar"), ["foo", "bar"]);
        assert_eq!(split_into_words("_foo-bar baz_"), ["foo", "bar", "baz"]);
        assert_eq!(
            split_into_words("fooBar_BazQuux"),
            ["foo", "Bar", "Baz", "Quux"]
        );
        assert_eq!(split_into_words("theHTTPServer"), ["the", "HTTP", "Server"]);
        assert_eq!(split_into_words("FooBARBaz"), ["Foo", "BAR", "Baz"]);
        assert_eq!(split_into_words("foo1Bar"), ["foo1", "Bar"]);
        assert!(split_into_words("").is_empty());
    }

    #[test]
    fn rules_name_fields_and_variants() {
        assert_eq!(RenameRule::SnakeCase.apply("FooBarBaz"), "foo_bar_baz");
        assert_eq!(
            RenameRule::SnakeCase.apply("theHTTPServer"),
            "the_http_server"
        );
        assert_eq!(RenameRule::CamelCase.apply("foo_bar"), "fooBar");
        assert_eq!(RenameRule::CamelCase.apply("FooBar"), "fooBar");
        assert_eq!(RenameRule::Lowercase.apply("FooBar"), "foobar");
        assert_eq!(RenameRule::Uppercase.apply("max_size"), "MAXSIZE");
        assert_eq!(RenameRule::SnakeCase.apply(""), "");
    }

    #[test]
    fn only_the_documented_rules_parse() {
        for rule in ["camelCase", "snake_case", "lowercase", "UPPERCASE"] {
            assert!(RenameRule::parse(rule).is_some(), "{rule}");
        }
        assert_eq!(RenameRule::parse("PascalCase"), None);
        assert_eq!(RenameRule::parse("kebab-case"), None);
    }
}
