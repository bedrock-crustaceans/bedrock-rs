//! Long chains and cycles of bases: resolved, flattened, printed and compared in the time and
//! memory their size takes.
//!
//! Each test holds the load of one file to the crate's one protocol: the text is built before
//! the clock starts; the pack of the one file is loaded on the clock; what was loaded is
//! checked after it stops. The walk was 19 s for a chain of 4 000; materialised per
//! definition, a growing chain of 6 000 took longer than 10 s, and one of 20 000 more memory
//! than the machine has.

use std::fmt::Write as _;

use crate::common::*;

/// A file of `count` definitions `d<i>@d<next(i)>`, with `d0` as given.
fn chained(count: usize, first: &str, next: impl Fn(usize) -> Option<usize>) -> String {
    let mut text = String::from("{ \"namespace\": \"a\"");
    for index in 0..count {
        match next(index) {
            Some(base) => write!(text, ", \"d{index}@d{base}\": {{}}").unwrap(),
            None => write!(text, ", \"d{index}\": {first}").unwrap(),
        }
    }
    text.push_str(" }");
    text
}

/// The smaller size of the long chains; the larger is four times it (20 000).
const LONG_CHAIN: usize = 5_000;

/// The stack of the one file `text` with its UI group loaded, and how long both took.
fn timed_load(text: &str) -> (UiStack, std::time::Duration) {
    bedrock_addon_core::test_cost::timed(|| {
        let stack = one_file(text);
        stack.ui();
        stack
    })
}

#[test]
fn a_chain_of_twenty_thousand_bases_resolves_in_linear_time() {
    bedrock_addon_core::test_cost::assert_linear_timed_at(
        "ui chain of bases",
        LONG_CHAIN,
        |count| {
            let text = chained(count, r#"{ "type": "panel", "layer": 3 }"#, |i| {
                i.checked_sub(1)
            });
            let (stack, took) = timed_load(&text);
            assert_eq!(stack.ui().controls().count(), count);
            let last = control(&stack, "a", &format!("d{}", count - 1));
            assert_eq!(last.get("layer"), Some(&json("3")));
            assert_eq!(last.get("type"), Some(&json(r#""panel""#)));
            assert!(findings(&stack).is_empty());
            took
        },
    );
}

#[test]
fn a_cycle_of_twenty_thousand_bases_resolves_in_linear_time() {
    bedrock_addon_core::test_cost::assert_linear_timed_at(
        "ui cycle of bases",
        LONG_CHAIN,
        |count| {
            let text = chained(count, "{}", |i| Some((i + 1) % count));
            let (stack, took) = timed_load(&text);
            assert_eq!(stack.ui().controls().count(), count);
            // every member of the cycle is reported, and nothing is inherited from an empty cycle
            assert_eq!(texts(&stack, "core/reference_cycle").len(), count);
            assert_eq!(control(&stack, "a", "d7").body(), json("{}"));
            took
        },
    );
}

/// A file of `count` definitions in namespace `a`: `d0` has a type, every other one names
/// the one before it as its base, and each adds a variable of its own (`$m<i>`), so the
/// flattened definitions together hold `count`² / 2 members.
fn growing_chain(count: usize) -> String {
    let mut text =
        String::from("{ \"namespace\": \"a\", \"d0\": { \"type\": \"panel\", \"$m0\": 0 }");
    for index in 1..count {
        write!(
            text,
            ", \"d{index}@d{}\": {{ \"$m{index}\": {index} }}",
            index - 1
        )
        .unwrap();
    }
    text.push_str(" }");
    text
}

/// How many definitions the growing chains have at the larger size.
const GROWING_CHAIN: usize = 4 * LONG_CHAIN;

/// The most memory this process has held, in bytes (`VmHWM`); `None` where the system does
/// not say.
fn peak_memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes * 1024)
}

#[test]
fn a_chain_where_every_definition_adds_a_member_loads_in_linear_time() {
    bedrock_addon_core::test_cost::assert_linear_timed_at(
        "ui growing chain",
        LONG_CHAIN,
        |count| {
            let text = growing_chain(count);
            let (stack, took) = timed_load(&text);
            assert_eq!(stack.ui().controls().count(), count);
            assert!(findings(&stack).is_empty());
            took
        },
    );
}

/// The process stays far below what the flattened table would take (200 million members at
/// 20 000).
#[test]
fn a_chain_where_every_definition_adds_a_member_loads_in_bounded_memory() {
    let _stack = one_file(&growing_chain(GROWING_CHAIN));
    let peak = peak_memory();
    if std::env::var_os("BEDROCK_ADDON_SMOKE_VERBOSE").is_some() {
        eprintln!("growing chain of {GROWING_CHAIN}: peak memory {peak:?} bytes");
    }
    assert!(peak.is_none_or(|peak| peak < 2 << 30), "{peak:?}");
}

#[test]
fn a_member_is_found_wherever_in_a_long_chain_it_is_written() {
    let stack = one_file(&growing_chain(GROWING_CHAIN));
    let last = control(&stack, "a", &format!("d{}", GROWING_CHAIN - 1));
    assert_eq!(last.get("type"), Some(&json(r#""panel""#)));
    assert_eq!(last.get("$m0"), Some(&json("0")));
    assert_eq!(last.get("$m7"), Some(&json("7")));
    assert_eq!(last.get("$nothing"), None);
}

/// The flattened definition is built when it is asked for, its members by key.
#[test]
fn the_flattened_definition_at_the_end_of_a_long_chain_lists_every_member_by_key() {
    let stack = one_file(&growing_chain(GROWING_CHAIN));
    let last = control(&stack, "a", &format!("d{}", GROWING_CHAIN - 1));
    let body = last.body();
    let body = body.as_object().unwrap();
    assert_eq!(body.len(), GROWING_CHAIN + 1);
    assert_eq!(body.keys().next().unwrap().as_str(), "$m0");
    assert_eq!(body.keys().next_back().unwrap().as_str(), "type");
}

#[test]
fn a_cycle_where_every_definition_adds_a_member_loads_in_linear_time() {
    bedrock_addon_core::test_cost::assert_linear_timed_at(
        "ui growing cycle",
        LONG_CHAIN,
        |count| {
            // d<i>@d<i+1>, the last one naming the first: each inherits around the cycle once
            let mut text = String::from("{ \"namespace\": \"a\"");
            for index in 0..count {
                write!(
                    text,
                    ", \"d{index}@d{}\": {{ \"$m{index}\": {index} }}",
                    (index + 1) % count
                )
                .unwrap();
            }
            text.push_str(" }");
            let (stack, took) = timed_load(&text);
            assert_eq!(texts(&stack, "core/reference_cycle").len(), count);
            let seventh = control(&stack, "a", "d7");
            assert_eq!(seventh.get("$m7"), Some(&json("7")));
            assert_eq!(seventh.get("$m6"), Some(&json("6")));
            assert_eq!(seventh.body().as_object().unwrap().len(), count);
            took
        },
    );
}

#[test]
fn children_naming_the_definitions_of_a_long_chain_are_checked_in_linear_time() {
    bedrock_addon_core::test_cost::assert_linear_timed_at(
        "ui children along a chain",
        LONG_CHAIN,
        |count| {
            // every definition of the chain writes a child that names the definition before it:
            // the child's type is the one the first definition writes, at the far end of the chain
            let mut text = String::from(
                "{ \"namespace\": \"a\", \"d0\": { \"type\": \"panel\", \"from\": [0, 0] }",
            );
            for index in 1..count {
                let base = index - 1;
                write!(text,
                ", \"d{index}@d{base}\": {{ \"$m{index}\": 1, \"controls\": [{{ \"c@a.d{base}\": {{ \"layer\": 1 }} }}] }}"
            ).unwrap();
            }
            // an animation at the near end of a chain of its own: its endpoints are inherited
            text.push_str(
                ", \"s0\": { \"anim_type\": \"size\", \"from\": [0, 0], \"to\": [\"100%\", 0] }",
            );
            for index in 1..count {
                write!(
                    text,
                    ", \"s{index}@s{}\": {{ \"duration\": {index} }}",
                    index - 1
                )
                .unwrap();
            }
            write!(
                text,
                ", \"bad@s{}\": {{ \"to\": [\"100% + 1px\", 0] }}",
                count - 1
            )
            .unwrap();
            text.push_str(" }");
            let (stack, took) = timed_load(&text);
            assert_eq!(stack.ui().controls().count(), 2 * count + 1);
            // the one finding is the animation whose own `to` does not pair with the inherited
            // `from`
            assert_eq!(
                texts(&stack, "json_ui/x_count_differs"),
                ["The animation needs to have the same number x values."]
            );
            assert_eq!(findings(&stack).len(), 1, "{:?}", findings(&stack));
            took
        },
    );
}

/// `Debug` names the base; nothing of the 19 999 definitions behind it is printed.
#[test]
fn a_definition_prints_its_base_and_not_its_chain() {
    let stack = one_file(&growing_chain(GROWING_CHAIN));
    let last = control(&stack, "a", &format!("d{}", GROWING_CHAIN - 1));
    let printed = format!("{last:?}");
    assert!(
        printed.contains(r#"inherited: From("a", "d19998")"#),
        "{printed}"
    );
    assert!(printed.len() < 600, "{}", printed.len());
    assert!(!printed.contains("$m19998"), "{printed}");
    assert!(format!("{:?}", control(&stack, "a", "d0")).contains("inherited: Nothing"));
}

#[test]
fn the_table_of_a_long_chain_prints_copies_and_compares_in_linear_time() {
    bedrock_addon_core::test_cost::assert_linear_at(
        "ui table printed, copied and compared",
        LONG_CHAIN,
        |count| {
            let stack = one_file(&growing_chain(count));
            stack.ui();
            (stack, count)
        },
        |(stack, count)| {
            let ui = stack.ui();
            let table = format!("{:?}", ui.namespaces);
            assert!(table.len() < count * 600, "{}", table.len());
            let copy = ui.namespaces.clone();
            assert_eq!(copy, ui.namespaces);
        },
    );
}

/// A copy of one definition keeps the chain alive by itself, and letting go of it at the far
/// end of the chain does not recurse through every base.
#[test]
fn a_copied_definition_outlives_its_table() {
    let stack = one_file(&growing_chain(GROWING_CHAIN));
    let alone = control(&stack, "a", &format!("d{}", GROWING_CHAIN - 1)).clone();
    drop(stack);
    assert_eq!(alone.get("$m0"), Some(&json("0")));
    drop(alone);
}
