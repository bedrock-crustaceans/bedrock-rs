//! `JsonPath`, the place of a finding inside its document: building it, its text, its segments
//! and what its text and its comparisons cost.

// The crate's one protocol for cost tests.
use bedrock_addon_core::test_cost as cost;
use bedrock_addon_json::JsonPath;

#[test]
fn a_json_path_pushes_pops_and_writes_its_segments() {
    let mut path = JsonPath::new();
    assert!(path.is_empty());
    assert_eq!(path.to_string(), "");
    path.push("minecraft:loot_table");
    path.push("pools");
    path.push_index(3);
    path.push("entries");
    assert_eq!(path.len(), 4);
    assert_eq!(path.to_string(), "minecraft:loot_table/pools/3/entries");
    assert!(path.pop());
    assert_eq!(path.to_string(), "minecraft:loot_table/pools/3");
    assert!(path.pop());
    assert!(path.pop());
    assert!(path.pop());
    assert!(path.is_empty());
    assert!(!path.pop(), "popping an empty path reports nothing popped");
    assert_eq!(path, JsonPath::default());
}

#[test]
fn an_appended_path_continues_with_its_keys_and_indices_unchanged() {
    let mut base = JsonPath::new();
    base.push("minecraft:block");
    let mut relative = JsonPath::new();
    relative.push("components");
    relative.push_index(2);
    relative.push("3");
    base.append(&relative);
    let mut expected = JsonPath::new();
    expected.push("minecraft:block");
    expected.push("components");
    expected.push_index(2);
    expected.push("3");
    assert_eq!(base, expected);
    base.append(&JsonPath::new());
    assert_eq!(base, expected, "an empty path appends nothing");
}

// A path's segments are readable without parsing its `Display` text.
#[test]
fn a_json_path_lists_its_segments() {
    use bedrock_addon_json::{JsonPath, JsonPathSegment};
    let mut path = JsonPath::new();
    path.push("minecraft:camera_preset");
    path.push("a/b");
    path.push_index(3);
    path.push("");
    let segments: Vec<JsonPathSegment<'_>> = path.segments().collect();
    assert_eq!(
        segments,
        [
            JsonPathSegment::Key("minecraft:camera_preset"),
            JsonPathSegment::Key("a/b"),
            JsonPathSegment::Index(3),
            JsonPathSegment::Key(""),
        ]
    );
    // `Display` keeps the key `a/b` one segment; the empty key is an empty segment.
    assert_eq!(path.to_string(), "minecraft:camera_preset/a~1b/3/");
    assert_eq!(JsonPath::new().segments().count(), 0);
}

/// A key that holds `/` is one segment in the text too. `Display` writes a key as a JSON
/// pointer (RFC 6901) token: `~` as `~0`, `/` as `~1`; an index and every other key as before.
#[test]
fn the_text_of_a_json_path_escapes_a_slash_and_a_tilde_in_a_key() {
    use bedrock_addon_json::JsonPath;
    let of = |keys: &[&str]| {
        let mut path = JsonPath::new();
        for key in keys {
            path.push(key);
        }
        path
    };
    assert_eq!(of(&["textures", "a/b"]).to_string(), "textures/a~1b");
    assert_eq!(of(&["c~d"]).to_string(), "c~0d");
    // `~` first, so a key that spells an escape is not read back as a slash.
    assert_eq!(of(&["~1"]).to_string(), "~01");
    assert_eq!(of(&["a/b~/"]).to_string(), "a~1b~0~1");
    // The two paths that printed alike print apart.
    assert_ne!(of(&["a/b"]).to_string(), of(&["a", "b"]).to_string());
    assert_eq!(of(&["a", "b"]).to_string(), "a/b");
    // A namespaced key, a dotted key and an index are written as they are.
    let mut path = of(&["minecraft:block", "geometry.x", "q.is_a('b')"]);
    path.push_index(10);
    assert_eq!(
        path.to_string(),
        "minecraft:block/geometry.x/q.is_a('b')/10"
    );
    // The text splits back into the segments: split at `/`, then `~1` to `/`, then `~0` to `~`.
    let path = of(&["a/b~/", "~1", "plain"]);
    let read_back: Vec<String> = path
        .to_string()
        .split('/')
        .map(|token| token.replace("~1", "/").replace("~0", "~"))
        .collect();
    assert_eq!(read_back, ["a/b~/", "~1", "plain"]);
}

/// A path of `segments` steps, a third of them keys the text escapes and a third indices, and
/// the same path once more: what a comparison is given.
fn long_path(segments: usize) -> (JsonPath, JsonPath) {
    let mut path = JsonPath::new();
    for step in 0..segments {
        match step % 3 {
            0 => path.push("minecraft:member"),
            1 => path.push("a/b~c"),
            _ => path.push_index(step),
        }
    }
    (path.clone(), path)
}

/// The text of a path and what a path answers for its segments cost the
/// segments, each once: `Display` writes each key to the formatter in the pieces between its
/// `~` and `/` (a key without either in one piece), and a comparison walks the two lists of
/// segments. By the crate's one protocol: four times the segments in under eight times the
/// time.
#[test]
fn the_text_and_the_comparisons_of_a_json_path_cost_its_segments() {
    use std::fmt::Write as _;
    let display = |(path, _): &(JsonPath, JsonPath)| {
        let mut text = String::new();
        write!(text, "{path}").unwrap();
        assert!(text.len() > 9 * path.len());
    };
    let compare = |(path, same): &(JsonPath, JsonPath)| {
        for _ in 0..40 {
            assert!(path == same && path.starts_with(same) && path.ends_with(same));
            assert_eq!(path.index_after("no such key"), None);
            assert!(!path.is_key("minecraft:member"));
        }
    };
    cost::assert_each_linear_at(
        120_000,
        long_path,
        &[
            ("the text of a path, segments", &display),
            ("the comparisons of a path, segments", &compare),
        ],
    );
}

/// A key without `~` and `/` is written as it is, in one piece and without a
/// search of its characters one by one: the text of 2000 paths of such keys (the paths of
/// nearly every finding) against the same keys and separators pushed to a `String` by hand.
/// Two times compared under the lock of the cost tests, not a bound on growth: each the best
/// of seven taken in turn so that both see the same neighbours, required to stay under eight
/// times the hand-written text (a search for the two characters a character at a time
/// costs about 24 times, looking through the key as bytes first about 3), and a time over the
/// bound is measured once more before it is believed.
#[test]
fn the_text_of_a_path_of_plain_keys_costs_little_more_than_its_keys() {
    use std::fmt::Write as _;
    const KEYS: [&str; 4] = [
        "minecraft:entity",
        "components",
        "minecraft:behavior.eat_block",
        "success_chance",
    ];
    let paths: Vec<JsonPath> = (0..2000).map(|_| JsonPath::of_keys(KEYS)).collect();
    let displayed = |text: &mut String| {
        for path in &paths {
            write!(text, "{path}").unwrap();
        }
    };
    let by_hand = |text: &mut String| {
        for _ in &paths {
            for (at, key) in KEYS.iter().enumerate() {
                if at > 0 {
                    text.push('/');
                }
                text.push_str(key);
            }
        }
    };
    // Twenty writings of the 2000 texts, timed; the text is the last writing's.
    let timed = |write: &dyn Fn(&mut String), text: &mut String| {
        cost::time_of(|| {
            for _ in 0..20 {
                text.clear();
                write(text);
            }
        })
    };
    let (mut text, mut expected) = (String::new(), String::new());
    let mut ratios = Vec::new();
    for _attempt in 0..2 {
        let (display, hand) = cost::alone_for(|| {
            let mut best = (std::time::Duration::MAX, std::time::Duration::MAX);
            for _ in 0..7 {
                best.0 = best.0.min(timed(&displayed, &mut text));
                best.1 = best.1.min(timed(&by_hand, &mut expected));
            }
            best
        });
        assert_eq!(text, expected);
        let ratio = display.as_secs_f64() / hand.as_secs_f64().max(1e-9);
        eprintln!(
            "cost: the text of 2000 paths {display:?}, their keys by hand {hand:?}, ratio {ratio:.2}"
        );
        if ratio < 8.0 {
            return;
        }
        ratios.push(ratio);
    }
    panic!("the text of the paths took {ratios:?} times the keys pushed by hand, twice");
}

/// What code asks of a path it asks of its segments, never of its text.
#[test]
fn a_json_path_answers_for_its_keys_prefixes_and_steps() {
    use bedrock_addon_json::{JsonPath, JsonPathSegment};
    let path = JsonPath::of_keys(["minecraft:block", "a/b", "c~d"]);
    assert_eq!(
        path.segments().collect::<Vec<_>>(),
        [
            JsonPathSegment::Key("minecraft:block"),
            JsonPathSegment::Key("a/b"),
            JsonPathSegment::Key("c~d"),
        ]
    );
    assert_eq!(JsonPath::of_keys(Vec::<String>::new()), JsonPath::new());
    // The last key is the key as written, not its escaped text.
    assert_eq!(path.last_key(), Some("c~d"));
    assert_eq!(JsonPath::of_keys(["a/b"]).last_key(), Some("a/b"));
    assert_eq!(JsonPath::new().last_key(), None);
    let mut element = JsonPath::of_keys(["list"]);
    element.push_index(2);
    assert_eq!(element.last_key(), None);
    // One member of the root.
    assert!(JsonPath::of_keys(["a/b"]).is_key("a/b"));
    assert!(!JsonPath::of_keys(["a", "b"]).is_key("a/b"));
    assert!(!JsonPath::of_keys(["a/b"]).is_key("a~1b"));
    assert!(!JsonPath::new().is_key(""));
    assert!(JsonPath::of_keys([""]).is_key(""));
    let mut zero = JsonPath::new();
    zero.push_index(0);
    assert!(!zero.is_key("0"));
    assert!(JsonPath::of_keys(["0"]).is_key("0"));
    // Prefixes and suffixes go by whole segments.
    let block = JsonPath::of_keys(["minecraft:block"]);
    assert!(path.starts_with(&block));
    assert!(path.starts_with(&path));
    assert!(path.starts_with(&JsonPath::new()));
    assert!(!path.starts_with(&JsonPath::of_keys(["minecraft:blo"])));
    assert!(!block.starts_with(&path));
    assert!(!JsonPath::of_keys(["a/b"]).starts_with(&JsonPath::of_keys(["a"])));
    assert!(path.ends_with(&JsonPath::of_keys(["a/b", "c~d"])));
    assert!(path.ends_with(&JsonPath::new()));
    assert!(!path.ends_with(&JsonPath::of_keys(["b", "c~d"])));
    assert!(!JsonPath::of_keys(["x/sound"]).ends_with(&JsonPath::of_keys(["sound"])));
    assert_eq!(
        path.strip_prefix(&block),
        Some(JsonPath::of_keys(["a/b", "c~d"]))
    );
    assert_eq!(path.strip_prefix(&path), Some(JsonPath::new()));
    assert_eq!(path.strip_prefix(&JsonPath::of_keys(["other"])), None);
    // The index after a member.
    let mut condition = JsonPath::of_keys(["minecraft:block", "permutations"]);
    condition.push_index(3);
    condition.push("condition");
    assert_eq!(condition.index_after("permutations"), Some(3));
    assert_eq!(condition.index_after("condition"), None);
    assert_eq!(condition.index_after("components"), None);
    assert_eq!(
        JsonPath::of_keys(["permutations", "3"]).index_after("permutations"),
        None,
        "a key of digits is no index"
    );
}

/// The two things the text of a path cannot tell apart, which its segments can.
#[test]
fn the_text_of_a_json_path_does_not_tell_a_digit_key_from_an_index_nor_one_empty_key_from_the_root()
{
    use bedrock_addon_json::JsonPath;
    let mut index = JsonPath::new();
    index.push_index(0);
    let key = JsonPath::of_keys(["0"]);
    assert_eq!(index.to_string(), key.to_string());
    assert_ne!(index, key);
    let empty_key = JsonPath::of_keys([""]);
    assert_eq!(empty_key.to_string(), JsonPath::new().to_string());
    assert_ne!(empty_key, JsonPath::new());
    assert!(!empty_key.is_empty());
    assert_eq!(JsonPath::of_keys(["a", "", "b"]).to_string(), "a//b");
}
