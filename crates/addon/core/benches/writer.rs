//! The writer (a value's own `ToJson`, `bedrock_addon_json::write_text` and `to_value`), over
//! documents built here: nothing is read from disk or a corpus, and a bench asserts nothing
//! about time.
//!
//! - `tree` is a typed document of 4 000 entries, each with an identifier, a float, an optional
//!   string and a Molang list, as a family's component list is, with its derived `ToJson`.
//! - `value` is an untyped `Value` of the same size, which is written by its own
//!   impl.
//!
//! Each group times the text and, for the typed tree, the `Value` the writer builds.
//!
//! ```text
//! cargo bench -p bedrock_addon_core --bench writer
//! ```

use std::fmt::Write as _;
use std::hint::black_box;

use bedrock_addon_core::id::{BlockId, Id};
use bedrock_addon_core::molang::{Molang, MolangList, MolangSource};
use bedrock_addon_core::schema::Json;
use bedrock_addon_json::Writing;
use bedrock_addon_json::{Value, WriteStyle, from_str_jsonc};
use bedrock_addon_json::{to_value, write_text};
use criterion::{Criterion, criterion_group, criterion_main};

const ENTRIES: u16 = 4_000;

#[derive(Debug, Json)]
struct Entry {
    #[schema(rename = "minecraft:id")]
    id: BlockId,
    weight: f32,
    #[schema(default)]
    note: Option<String>,
    cost: MolangList,
}

#[derive(Debug, Json)]
struct Tree {
    format_version: String,
    entries: Vec<Entry>,
}

fn tree() -> Tree {
    let entries = (0..ENTRIES)
        .map(|n| Entry {
            id: Id::parse(format!("demo:block_{n}")),
            weight: f32::from(n) * 0.25,
            note: (n % 3 == 0).then(|| format!("entry {n}")),
            cost: if n % 2 == 0 {
                MolangList::One(Molang::Const(f32::from(n)))
            } else {
                MolangList::Many(vec![
                    MolangList::One(Molang::Expr(MolangSource::string_without_context(
                        "query.life_time",
                    ))),
                    MolangList::One(Molang::Const(0.5)),
                ])
            },
        })
        .collect();
    Tree {
        format_version: "1.21.60".to_owned(),
        entries,
    }
}

fn value() -> Value {
    let mut text = String::from(r#"{"format_version":"1.21.60","entries":["#);
    for n in 0..ENTRIES {
        if n > 0 {
            text.push(',');
        }
        write!(
            text,
            r#"{{"minecraft:id":"demo:block_{n}","weight":{n}.25,"note":"entry {n}","cost":[{n},"query.life_time"]}}"#
        )
        .expect("a string takes the write");
    }
    text.push_str("]}");
    from_str_jsonc(&text).expect("the document is JSON")
}

fn style() -> WriteStyle {
    WriteStyle::default()
}

fn tree_group(c: &mut Criterion) {
    let tree = tree();
    let mut group = c.benchmark_group("tree");
    group.bench_function("text", |b| {
        b.iter(|| {
            let mut out = Vec::new();
            write_text(black_box(&tree), &mut out, style(), Writing::REAL).expect("writes");
            out
        });
    });
    group.bench_function("value", |b| {
        b.iter(|| to_value(black_box(&tree), Writing::REAL).expect("writes"));
    });
    group.finish();
}

fn value_group(c: &mut Criterion) {
    let value = value();
    let mut group = c.benchmark_group("value");
    group.bench_function("text", |b| {
        b.iter(|| {
            let mut out = Vec::new();
            write_text(black_box(&value), &mut out, style(), Writing::REAL).expect("writes");
            out
        });
    });
    group.finish();
}

criterion_group!(benches, tree_group, value_group);
criterion_main!(benches);
