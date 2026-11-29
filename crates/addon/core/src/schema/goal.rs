//! What a goal row of `#[derive(Components)]` emits for its goal type: [`GoalMeta`], the
//! goal parse table's function type, and the visitor its `visit_goals` hands each goal type to.

use crate::diagnostic::Diagnostics;
use crate::document::Component;
use crate::load::LoadContext;
use crate::version::FormatVersion;
use bedrock_addon_json::JsonSlice;
use bedrock_addon_json::descriptor::Descriptor;

/// The two facts of a goal the component row states: its typed version (`typed = ".."` on the
/// row) and its `priority`, which the goal's `Schema` getter answers (`fallback` on
/// the goal's `priority` field). Implemented by `#[derive(Components)]` for each `goal` row.
pub trait GoalMeta {
    /// The format version from which the game reads the goal with its typed struct.
    const TYPED: FormatVersion;

    /// The goal's priority, its fallback where the document has none.
    fn priority(&self) -> i32;
}

/// The parse of a goal by the document's format version, `C` the family's component enum: what
/// a `goal` row puts in the enum's `VERSIONED` table (`versioned::<T>` of the enum's
/// `versioned = path`).
pub type VersionedParseFn<C> =
    fn(JsonSlice<'_>, FormatVersion, &LoadContext, &mut Diagnostics) -> Option<C>;

/// What a family's `visit_goals` (emitted by `#[derive(Components)]` for its `goal` rows)
/// hands each goal to: its key, the format version from which the game reads it typed, and
/// its type, `C` the family's component enum. A test that needs each goal as a type (a round
/// trip through the goal's own writer) collects them with it.
// hidden: emitted by the schema derives
#[doc(hidden)]
pub trait GoalVisitor<C> {
    /// One goal: the key `key`, typed from `typed`, read as `T`.
    fn goal<T>(&mut self, key: &'static str, typed: FormatVersion)
    where
        T: Component<Set = C> + bedrock_addon_json::ToJson + PartialEq + core::fmt::Debug;
}

/// The `fallback` integer of the field `name` of the struct `descriptor` describes: what a goal
/// row's `GoalMeta::priority` answers for an absent `priority`. A `const fn`, so a goal struct
/// whose `priority` declares no integer fallback fails to compile where the row's impl is
/// emitted.
// hidden: emitted by the schema derives
#[doc(hidden)]
pub const fn int_fallback(descriptor: &Descriptor, name: &str) -> i64 {
    let fields = descriptor.fields();
    let mut index = 0;
    while index < fields.len() {
        if same(fields[index].rust_name, name) {
            if let Some(text) = fields[index].constraints.fallback {
                return integer(text);
            }
            panic!("a goal's `priority` field declares no `fallback = <integer>`");
        }
        index += 1;
    }
    panic!("a goal struct has no `priority` field");
}

/// The integer a fallback's JSON text is, with an optional leading `-`; any other text is not
/// one.
const fn integer(text: &str) -> i64 {
    let digits = text.as_bytes();
    let (negative, mut index) = match digits {
        [b'-', ..] => (true, 1),
        _ => (false, 0),
    };
    assert!(
        index < digits.len(),
        "a goal's `priority` fallback is not an integer"
    );
    let mut value: i64 = 0;
    while index < digits.len() {
        assert!(
            digits[index].is_ascii_digit(),
            "a goal's `priority` fallback is not an integer"
        );
        value = value * 10 + (digits[index] - b'0') as i64;
        index += 1;
    }
    if negative { -value } else { value }
}

/// `a == b`, in a `const fn`.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut index = 0;
    while index < a.len() {
        if a[index] != b[index] {
            return false;
        }
        index += 1;
    }
    true
}
