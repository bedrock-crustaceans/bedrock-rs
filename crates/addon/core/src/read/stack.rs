//! The stack of the recursive walks: the switch is `bedrock_addon_json::stack`'s, and its rule
//! is told there. What stays here is its measure: the margin test below runs each walk of this
//! crate (the typed read, the walk for null members) in a child process on half of what
//! `to_stay` asks a thread to have left, for the costliest shapes (a struct that holds itself
//! in a list, a map or a box, an untagged enum); `tests/json_stack.rs` reads documents at the
//! depth limit on a thread with a megabyte.

pub(crate) use bedrock_addon_json::stack::with_stack_for;

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use indexmap::IndexMap;

    use crate::diagnostic::Diagnostics;
    use crate::read::{Node, Read};
    use crate::schema::{FromJson, Schema};
    use crate::versioning::Reading;
    use bedrock_addon_json::JsonPath;
    use bedrock_addon_json::Value;
    use bedrock_addon_json::parse::{Options, parse};
    use bedrock_addon_json::stack::{made, to_stay};

    /// A struct with an untyped member.
    #[derive(Debug, PartialEq, Schema)]
    struct Sidecar {
        a: Option<Value>,
    }

    /// A struct that holds itself in a list (`DeprecatedDefinitionEvent`'s shape).
    #[derive(Debug, PartialEq, Schema)]
    struct Tree {
        a: Option<Vec<Tree>>,
    }

    /// A struct that holds itself in a map.
    #[derive(Debug, PartialEq, Schema)]
    struct Named {
        a: Option<IndexMap<String, Option<Named>>>,
    }

    /// A struct that holds itself in a box (`RawTypeDesc`'s shape).
    #[derive(Debug, PartialEq, Schema)]
    struct Chain {
        a: Option<Box<Chain>>,
    }

    /// An untagged enum that holds itself in a list, as a Molang list does.
    #[derive(Debug, PartialEq, Schema)]
    #[schema(untagged)]
    #[repr(u8)]
    #[allow(dead_code, reason = "read, never looked at")]
    enum Lists {
        Many(Vec<Lists>),
        One(u8),
    }

    /// An untagged enum, a box and a struct for each level: no type of the crates, the
    /// costliest shape found.
    #[derive(Debug, PartialEq, Schema)]
    #[schema(untagged)]
    #[repr(u8)]
    #[allow(dead_code, reason = "read, never looked at")]
    enum Either {
        Many(Vec<Either>),
        One { a: Option<Box<Either>> },
    }

    /// `open` `levels` times around `bottom`, closed.
    fn nest(levels: usize, open: fn(usize) -> &'static str, bottom: &str) -> String {
        let mut text = String::new();
        for level in 0..levels {
            text.push_str(open(level));
        }
        text.push_str(bottom);
        for level in (0..levels).rev() {
            text.push(if open(level).starts_with('[') {
                ']'
            } else {
                '}'
            });
        }
        text
    }

    fn objects(_: usize) -> &'static str {
        "{\"a\":"
    }

    fn mixed(level: usize) -> &'static str {
        if level.is_multiple_of(2) {
            "{\"a\":"
        } else {
            "["
        }
    }

    /// Whether the reader reads `T` from `text`, called without `with_stack_for`: on the
    /// stack there is.
    fn reads<T: FromJson>(text: &str) -> bool {
        let Ok(parsed) = parse(text, Options::default()) else {
            return false;
        };
        let mut found = Diagnostics::default();
        let mut read = Read::new(Reading::OWN, &mut found);
        T::from_json(&Node::parsed(&parsed, JsonPath::new()), &mut read).is_some()
    }

    /// A walk of the reader's by name: the share of [`to_stay`] its thread is given, as a
    /// divisor and a multiplier, and whether the walk of a text or value `levels` deep ends
    /// well.
    type Walk = (&'static str, (usize, usize), fn(usize) -> bool);

    /// The walks `with_stack_for` lets run on a thread's own stack, each on half of what it asks
    /// the thread to have left: a margin of two in the build the test is built in. The
    /// last is no type of the crates: it has three quarters.
    const WALKS: &[Walk] = &[
        ("a struct with an untyped member", (1, 2), |levels| {
            reads::<Sidecar>(&nest(levels, objects, "7"))
        }),
        ("a struct that holds itself in a list", (1, 2), |levels| {
            let bottom = if levels.is_multiple_of(2) { "" } else { "null" };
            reads::<Tree>(&nest(levels, mixed, bottom))
        }),
        ("a struct that holds itself in a map", (1, 2), |levels| {
            reads::<Named>(&nest(levels, objects, "null"))
        }),
        ("a struct that holds itself in a box", (1, 2), |levels| {
            reads::<Chain>(&nest(levels, objects, "null"))
        }),
        (
            "an untagged enum that holds itself in a list",
            (1, 2),
            |levels| reads::<Lists>(&nest(levels, |_| "[", "7")),
        ),
        (
            "an untagged enum, a box and a struct a level",
            (3, 4),
            |levels| reads::<Either>(&nest(levels, objects, "null")),
        ),
    ];

    /// The child of the test below: one walk at one depth, on a thread with its share of
    /// the stack the reader asks a thread to have left. Without the variable it is no child.
    #[test]
    #[ignore = "no test of its own: the child process of the test below, which runs it with --ignored"]
    fn child() {
        let Ok(case) = std::env::var("JSON_STACK_MARGIN") else {
            return;
        };
        let mut parts = case.split(' ').map(|part| part.parse::<usize>().unwrap());
        let (walk, levels) = (parts.next().unwrap(), parts.next().unwrap());
        let (_, (times, of), run) = WALKS[walk];
        let ended = std::thread::Builder::new()
            .stack_size(to_stay(levels) * times / of)
            .spawn(move || run(levels))
            .unwrap()
            .join()
            .unwrap();
        assert!(ended, "JSON_STACK_MARGIN: the walk failed");
    }

    /// What a thread must have left for a walk to stay on it is twice what the walk takes,
    /// in the build at hand (run with `--release` for the optimised sizes): each walk ends
    /// well on half of it, at one level, at the depth of an ordinary file and at the limit.
    /// A stack that overflows ends the child, not this test.
    #[test]
    fn a_walk_that_stays_on_the_thread_s_stack_has_twice_what_it_takes() {
        let mut failures = Vec::new();
        for (walk, (name, _, _)) in WALKS.iter().enumerate() {
            for levels in [1, 16, bedrock_addon_json::MAX_JSON_DEPTH] {
                let output = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "json::stack::tests::child",
                        "--ignored",
                        "--test-threads=1",
                        "--nocapture",
                    ])
                    .env("JSON_STACK_MARGIN", format!("{walk} {levels}"))
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .output()
                    .unwrap();
                if !output.status.success() {
                    let said = String::from_utf8_lossy(&output.stderr);
                    let why = said
                        .lines()
                        .find(|line| line.contains("overflow") || line.contains("JSON_STACK"))
                        .unwrap_or("no message");
                    failures.push(format!(
                        "{name}, {levels} levels: {} ({why})",
                        output.status
                    ));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// The stack made is never the smaller of the two.
    #[test]
    fn the_stack_made_is_larger_than_the_stack_to_stay_on() {
        for levels in [0, 1, 16, 128, 100_000] {
            assert!(made(levels) >= to_stay(levels));
        }
    }
}
