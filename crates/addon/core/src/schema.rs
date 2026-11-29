//! What `#[derive(Schema)]` implements.
//!
//! The derives `Json` and `Schema` are re-exported here, so that
//! `use bedrock_addon_core::schema::Schema;` imports the derive and the trait at once. Beside it: the [`Schema`] trait, the
//! facts a descriptor links beyond its wire shape ([`Facts`]), the read the derive emits ([`FromJson`], member by member on the
//! reader kit), the context a derived check reports to ([`SchemaCx`]), the grading of
//! a failed member both it and the reader kit apply ([`grade`]), and what
//! `#[derive(Components)]` emits for a goal row ([`GoalMeta`]) and per row
//! ([`ComponentRow`]).

mod component;
mod cx;
mod default;
mod facts;
mod from_json;
mod goal;
mod grading;
mod molang_leaves;
mod range;
mod sides;
mod walk;
mod write;

// The derive macros `Json` and `Schema`, in the macro namespace; the trait `Schema` of the same
// name is below.
pub use bedrock_addon_derive::{Json, Schema};

// hidden: emitted by the schema derives
#[doc(hidden)]
pub use component::find_row;
pub use component::{
    ComponentRow, Shorthand, ShorthandRows, ShorthandShape, misshapen_shorthand_rows,
    shorthand_shape,
};
pub use cx::{BoundRules, SchemaCx, TreeWording, Verdict};
pub use range::VersionRange;
// hidden: emitted by the schema derive
pub use from_json::FromMembers;
#[doc(hidden)]
pub use from_json::derived as derive_support;
pub use from_json::{
    ElementFailure, FromJson, KeyPattern, Keys, MapKey, MolangLeaf, from_value, from_value_ref,
    read_document, read_each, read_entries, read_iterated, read_iterated_silently, read_keyed,
    read_later, read_list, read_value,
};
// hidden: emitted by the schema derives
#[doc(hidden)]
pub use default::{DefaultFault, default_refused, default_round_trip};
// hidden: emitted by the schema derives
#[doc(hidden)]
pub use goal::int_fallback;
// hidden: emitted by the schema derives
pub use facts::{Facts, UnknownRule};
#[doc(hidden)]
pub use goal::GoalVisitor;
pub use goal::{GoalMeta, VersionedParseFn};
pub use grading::{Grading, grade};
// hidden: schema support the families' hand-written rows name; API not yet reviewed
#[doc(hidden)]
pub use sides::{Found, Side, Sides};
// hidden: emitted by the schema derives; hand-written rows name it too
#[doc(hidden)]
pub use walk::{Bounded, End, Number, SchemaFields, member};
pub use walk::{Schema, UnknownName};
pub use write::{write_value, write_value_with};
