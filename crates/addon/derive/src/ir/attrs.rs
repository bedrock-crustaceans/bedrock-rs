//! What the attributes of a container, a variant and a field state: the keys of the JSON shape
//! and the add-on's keys (the add-on's facts and the read's rules), as `parse` read them.

use crate::rename::RenameRule;
use proc_macro2::{Span, TokenStream};
use syn::{Error, Expr, Ident, Result, Type};

use super::Version;

/// One entry of an attribute's list: its key in the spelling of `#[schema(..)]` (`min`,
/// `skip_read`, `via`), what kind of key that is, and the tokens after its `=` (or inside its
/// parentheses), if any.
pub(crate) struct Entry {
    pub key: String,
    pub kind: KeyKind,
    pub value: Option<TokenStream>,
    pub span: Span,
}

/// What an entry's key is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyKind {
    /// A key of the JSON shape: `rename`, `default`, `skip`, `flatten`, `via`, ..
    Shape,
    /// One of the add-on's keys: `since_format`, `min`, `read_with`, ..
    Addon,
    /// A key written with a path (`min`, `crate::schema::min`): the derive reads the
    /// key alone, `key` is the path's last segment.
    Pathed,
    /// No key the derives know.
    Unknown,
}

impl Entry {
    /// An add-on key, `min` → `Some("min")`.
    pub(crate) fn addon_key(&self) -> Option<&str> {
        (self.kind == KeyKind::Addon).then_some(self.key.as_str())
    }

    /// A key of the JSON shape, `default` → `Some("default")`.
    pub(crate) fn shape_key(&self) -> Option<&str> {
        (self.kind == KeyKind::Shape).then_some(self.key.as_str())
    }

    /// The value as an expression; a key without one is `None` here. A value
    /// a `macro_rules!` variable stands for arrives in an invisible group, which is looked
    /// through: `rename = $text` is `rename = "a"`.
    pub(crate) fn expr(&self) -> Option<Result<Expr>> {
        self.value.clone().map(|value| {
            let mut expr: Expr = syn::parse2(value)?;
            while let Expr::Group(group) = expr {
                expr = *group.expr;
            }
            Ok(expr)
        })
    }
}

/// The comparison of a bound key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Min,
    Max,
    Above,
    Below,
}

impl Op {
    pub(crate) fn from_key(key: &str) -> Option<Self> {
        match key {
            "min" => Some(Self::Min),
            "max" => Some(Self::Max),
            "above" => Some(Self::Above),
            "below" => Some(Self::Below),
            _ => None,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Min => "min",
            Self::Max => "max",
            Self::Above => "above",
            Self::Below => "below",
        }
    }

    /// Whether `self` and `other` bound the same side.
    pub(crate) fn same_side(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Min | Self::Above, Self::Min | Self::Above)
                | (Self::Max | Self::Below, Self::Max | Self::Below)
        )
    }
}

/// What a bound compares with: a number literal (a leading `-` allowed) or a sibling field.
pub(crate) enum LimitDecl {
    Num(Expr),
    Field(Ident),
}

/// One bound key on a field.
pub(crate) struct BoundDecl {
    pub op: Op,
    pub limit: LimitDecl,
    pub span: Span,
}

/// `default` on a field: bare (the type's `Default`) or `= expr`.
pub(crate) struct DefaultDecl {
    pub value: Option<Expr>,
    pub span: Span,
}

/// One `era(ERA, key = value, ..)` on a field: the keys that hold in a document whose
/// format is in `era` (an expression of type `schema::VersionRange`), in place of the field's
/// own.
pub(crate) struct EraDecl {
    pub era: Expr,
    pub wrong_type: Option<Expr>,
    pub missing: Option<Expr>,
    pub invalid: Option<Expr>,
    /// `molang = SPEC`: the field's Molang spec in the era, for the walk of a document of that
    /// format and for the read of the member.
    pub molang: Option<Expr>,
    pub span: Span,
}

impl EraDecl {
    /// Whether the era states a code for the member, in place of the field's own.
    pub(crate) fn has_codes(&self) -> bool {
        self.wrong_type.is_some() || self.missing.is_some() || self.invalid.is_some()
    }
}

/// Where the attributes stand, for the placement errors.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Struct,
    Enum,
    /// An untagged enum with data.
    Untagged,
    /// An internally (`tag = ".."`) or externally tagged enum with data.
    Tagged,
    Field,
    Variant,
    /// A variant of an untagged enum with data.
    UntaggedVariant,
    /// A variant of a tagged enum with data.
    TaggedVariant,
}

/// A key with a value of its own and where it is written.
pub(crate) type Spanned<T> = Option<(T, Span)>;

/// What a field declares.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools, reason = "one flag per attribute read")]
pub(crate) struct FieldAttrs {
    pub default: Option<DefaultDecl>,
    pub rename: Option<String>,
    /// `alias`: a second JSON name the member is read by.
    pub alias: Option<String>,
    /// `skip`: neither read nor written.
    pub skip: bool,
    /// `skip_read`: written, not read.
    pub skip_read: bool,
    /// `skip_write`: read, not written.
    pub skip_write: bool,
    /// `skip_write_if = path`: not written where `path(&value)` holds.
    pub skip_write_if: Option<Expr>,
    /// `omit_empty`: not written where the value's `is_empty()` holds.
    pub omit_empty: bool,
    pub flatten: bool,
    /// `via = Type`: the type the value is written (and described) through.
    pub via: Option<Type>,
    /// `write_with = path`: the value's writer, `fn(&T, &mut Writer) -> Result<(), EncodeError>`
    /// (`T` of an `Option<T>` field, whose `None` is no member).
    pub write_with: Option<Expr>,
    pub since_format: Option<Version>,
    pub since_engine: Option<Version>,
    /// `until_engine`: the engine from which the member is gone.
    pub until_engine: Option<Version>,
    pub unknown: Option<String>,
    pub fallback: Spanned<Expr>,
    pub bounds: Vec<BoundDecl>,
    /// `multiple_of`, as the `f64` it compares with.
    pub multiple_of: Spanned<f64>,
    pub molang: Spanned<Expr>,
    pub molang_with: Spanned<Expr>,
    /// `read_with = path`: the field's read, `fn(&Node, &mut Read) -> Option<T>`.
    pub read_with: Spanned<Expr>,
    /// `absent_with = path`: the field's value when the object lacks the member (or holds
    /// a `null` the reading takes for absence), `fn(&Node, &mut Read) -> Option<T>` given the
    /// object.
    pub absent_with: Spanned<Expr>,
    /// `read_beside = path`: the field's read given its object,
    /// `fn(&Node, &Node, &mut Read) -> Option<T>`.
    pub read_beside: Spanned<Expr>,
    /// `check_with = path`: the field's check, `fn(&mut T, &mut SchemaCx)`, in place of
    /// the walk into its type.
    pub check_with: Spanned<Expr>,
    /// `min_len`, `max_len`: the number of elements the field holds.
    pub min_len: Spanned<usize>,
    pub max_len: Spanned<usize>,
    pub foreign_event: Option<Span>,
    /// `required`: an `Option` field the document must write.
    pub required: Option<Span>,
    /// The read's codes: `wrong_type`, `missing`, `invalid`,
    /// `negative`; each a `CodeDef<0>`, or a `CodeDef<1>` fed the read's subject
    /// (`Read::subject`), emitted as `MemberCode::of(&CODE)` (a code of more arguments fails
    /// to compile there).
    pub wrong_type: Spanned<Expr>,
    pub missing: Spanned<Expr>,
    pub invalid: Spanned<Expr>,
    pub negative: Spanned<Expr>,
    /// `finite`: a float beyond its width reads as its largest finite value.
    pub finite: Option<Span>,
    /// `low_code`, `high_code`: what a value outside the field's low or high
    /// bound is told as, an expression of type `Code`, made when it is told.
    pub low_code: Spanned<Expr>,
    pub high_code: Spanned<Expr>,
    /// `kept`: the game logs a value outside the field's bounds and keeps it.
    pub kept: Option<Span>,
    /// `keys = KEYS`: the rule a map's member names are read by, a `schema::Keys`.
    pub keys: Spanned<Expr>,
    /// `iterated`: the list is iterated as jsoncpp iterates a value.
    pub iterated: Option<Span>,
    /// `drop`: a failed element is left out alone, the rest of the list kept.
    pub drop: Option<Span>,
    /// `ends`: a member that fails or is missing ends the read of its struct there.
    pub ends: Option<Span>,
    /// `reads_null`: a `null` member of an `Option` field is read as a value.
    pub reads_null: Option<Span>,
    /// `scope`: the field's value is in scope for the members read after it.
    pub scope: Option<Span>,
    /// `reads_absent`: a member the object lacks is read, as the `null` jsoncpp gives.
    pub reads_absent: Option<Span>,
    /// `if_kind`: a member of another JSON kind than the field's type takes is absent.
    pub if_kind: Option<Span>,
    /// `guard = path`: a rule run before the member is read; `false` ends the struct.
    pub guard: Spanned<Expr>,
    /// `or_kept`: `true` for `"told"`, `false` for `"silent"`.
    pub or_kept: Spanned<bool>,
    /// `members = ["a", "b"]`: the members of the struct's object the field is fed by.
    pub members: Spanned<Vec<String>>,
    /// `read_by`: the parts of the game that read the member.
    pub read_by: Spanned<Vec<String>>,
    /// `getter`: the getter the game reads the member with.
    pub getter: Spanned<String>,
    /// `era(ERA, ..)`, each: the keys that hold in one era of the document's format.
    pub eras: Vec<EraDecl>,
    /// Where the first stored key (`since_format`, `since_engine`, `until_engine`, `unknown`)
    /// is written.
    pub stored: Option<Span>,
    /// Every entry of its `#[schema(..)]` lists, for the placement rules.
    pub entries: Vec<Entry>,
    /// What the entries' values gave when they were read: each malformed key's error.
    pub errors: Vec<Error>,
}

impl FieldAttrs {
    /// Whether the read leaves the field out: `skip` or `skip_read`.
    pub(crate) fn skipped(&self) -> bool {
        self.skip || self.skip_read
    }

    /// Whether the writer leaves the field out: `skip` or `skip_write`.
    pub(crate) fn unwritten(&self) -> bool {
        self.skip || self.skip_write
    }

    /// Where the field states its first add-on key, if it states any.
    pub(crate) fn any_addon_key(&self) -> Option<Span> {
        // After the fallback, the bounds and the step, in this order.
        let valued = [
            &self.molang,
            &self.molang_with,
            &self.read_with,
            &self.absent_with,
            &self.read_beside,
            &self.wrong_type,
            &self.missing,
            &self.invalid,
            &self.negative,
        ];
        self.fallback
            .as_ref()
            .map(|(_, s)| *s)
            .or_else(|| self.bounds.first().map(|b| b.span))
            .or_else(|| self.multiple_of.as_ref().map(|(_, s)| *s))
            .or_else(|| valued.iter().find_map(|v| v.as_ref().map(|(_, s)| *s)))
            .or(self.finite)
            .or(self.iterated)
            .or(self.drop)
            .or(self.reads_null)
            .or(self.scope)
            .or(self.reads_absent)
            .or(self.if_kind)
            .or_else(|| self.guard.as_ref().map(|(_, s)| *s))
            .or_else(|| self.or_kept.map(|(_, s)| s))
            .or_else(|| self.members.as_ref().map(|(_, s)| *s))
            .or_else(|| self.check_with.as_ref().map(|(_, s)| *s))
            .or_else(|| self.low_code.as_ref().map(|(_, s)| *s))
            .or_else(|| self.high_code.as_ref().map(|(_, s)| *s))
            .or_else(|| self.keys.as_ref().map(|(_, s)| *s))
            .or(self.kept)
            .or_else(|| self.min_len.as_ref().map(|(_, s)| *s))
            .or_else(|| self.max_len.as_ref().map(|(_, s)| *s))
            .or(self.foreign_event)
            .or(self.required)
            .or_else(|| self.read_by.as_ref().map(|(_, s)| *s))
            .or_else(|| self.getter.as_ref().map(|(_, s)| *s))
            .or_else(|| self.eras.first().map(|era| era.span))
            .or(self.stored)
    }
}

/// What a struct or enum declares.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools, reason = "one flag per attribute read")]
pub(crate) struct ContainerAttrs {
    pub rename_all: Option<RenameRule>,
    pub transparent: bool,
    /// `untagged`.
    pub untagged: bool,
    /// `tag = ".."`: the member that names an internally tagged enum's variant.
    pub tag: Option<String>,
    /// `content = ".."` beside `tag`: the member of an adjacently tagged enum's payload.
    pub content: Spanned<String>,
    /// `deny_unknown_fields`.
    pub deny_unknown_fields: bool,
    /// `via = Type` on the container: the type the value is written (and described) through.
    pub via: Option<Type>,
    /// `write_with = path` on the container: its writer, `fn(&Self, &mut Writer) ->
    /// Result<(), EncodeError>`; the derive describes the type as opaque.
    pub write_with: Option<Expr>,
    /// The container `default`, which a `Schema` type refuses.
    pub default: Option<Span>,
    pub unknown: Option<String>,
    /// `order = "game"`: the enum keeps its own `ALL`.
    pub order_game: bool,
    /// `string_only`: the enum reads a string and nothing else.
    pub string_only: bool,
    /// `rule = path`: a rule across the fields of the struct.
    pub rule: Spanned<Expr>,
    /// `after_read = path`: a rule over the value the read has just built (a struct's, or
    /// the variant a tagged enum read, internally or externally).
    pub after_read: Spanned<Expr>,
    /// `after_members = path`: a rule over the value built from the members, before the
    /// unknown members told after them.
    pub after_members: Spanned<Expr>,
    /// `quiet = [..]`: the unknown members the read keeps and tells nothing of.
    pub quiet: Vec<String>,
    /// `unknown_with = path`: the rule of each unknown member, from its name.
    pub unknown_with: Spanned<Expr>,
    /// `trigger`: the struct is an event trigger itself.
    pub trigger: bool,
    /// `molang = SPEC` on a struct: the default spec of the Molang walk below it.
    pub molang: Spanned<Expr>,
    /// `molang_with = path` on a struct: its Molang walk, in place of the walk over its
    /// fields.
    pub molang_with: Spanned<Expr>,
    /// `invalid = CODE` on an enum with data: the code of a value that names no variant.
    pub invalid: Spanned<Expr>,
    /// `tag_with = path` on an internally tagged enum, or on an externally tagged one
    /// whose every variant holds a value (flattened into a struct): the function that names the
    /// variant of an object.
    pub tag_with: Spanned<Expr>,
    /// `wrong_type = CODE` on a tuple struct: the code of a value that is no array.
    pub wrong_type: Spanned<Expr>,
    /// `arity = CODE` on a tuple struct: the code of an array of another length.
    pub arity: Spanned<Expr>,
    /// `guard = path` on a struct: a rule run after the members, before
    /// `after_members` and the unknown ones; `false` ends the read.
    pub guard: Spanned<Expr>,
    /// Each add-on key written on the container, with its span: for the refusals of a key
    /// the container's kind of read has no place for.
    pub spans: Vec<(String, Span)>,
    /// Every entry of its `#[schema(..)]` lists, for the placement rules.
    pub entries: Vec<Entry>,
    /// What the entries' values gave when they were read.
    pub errors: Vec<Error>,
}

/// What a variant declares.
#[derive(Default)]
pub(crate) struct VariantAttrs {
    /// `rename`: its name.
    pub rename: Option<String>,
    /// `rename_all`: its members' names.
    pub rename_all: Option<RenameRule>,
    /// A struct variant's checked `unknown`.
    pub unknown: Option<String>,
    /// A tagged enum's variant's engines (`since_engine`, `until_engine`), stored for
    /// the code that names the variant.
    pub since_engine: Option<Version>,
    pub until_engine: Option<Version>,
    /// Every entry of its `#[schema(..)]` lists, for the placement rules.
    pub entries: Vec<Entry>,
    /// What the entries' values gave when they were read.
    pub errors: Vec<Error>,
}
