//! The arm of an untagged enum the reader takes a JSON value as, without the typed value: an
//! object's arm by its keys ([`untagged_arm`]), a scalar's by the profile ([`choose_scalar_arm`]),
//! and the lookup of a key among a struct's fields ([`find_field`]) both share with the null
//! finder. Every walk is over the descriptors of the types ([`Descriptor`]); the arms are the
//! untagged enum's variants.

use std::borrow::Cow;

use bedrock_addon_json::descriptor::{
    Descriptor, Field, Form, Kind, Scalar as WireScalar, Special, Variant,
};

use crate::read::{Declared, ScalarRules, Scalars, Token, Verdict, judge};
use bedrock_addon_json::Value;

/// What a type is on the wire for a walk of its structure: its descriptor's kind, except that a
/// type read and written through another (`via`), and the leaves that hold no members the walk
/// could see (unknown members, the extra marker), are opaque, and the untyped value is `Value`.
pub(crate) fn own_kind(descriptor: &Descriptor) -> Kind {
    match descriptor.special {
        Some(Special::Value) => return Kind::Value,
        Some(Special::UnknownMembers | Special::Extra) => return Kind::Opaque,
        _ => {}
    }
    if descriptor.via {
        return Kind::Opaque;
    }
    descriptor.kind
}

/// The type a field or an element is: its descriptor, and whether the field is read through
/// another type (`via`, then it is none of the kinds a walk reads).
#[derive(Clone, Copy)]
pub(crate) struct Ty {
    pub(crate) descriptor: &'static Descriptor,
    via: bool,
}

impl Ty {
    pub(crate) fn of_field(field: &'static Field) -> Self {
        Self {
            descriptor: field.descriptor(),
            via: field.via,
        }
    }

    /// The type a descriptor describes.
    pub(crate) fn of(descriptor: &'static Descriptor) -> Self {
        Self {
            descriptor,
            via: false,
        }
    }

    pub(crate) fn kind(self) -> Kind {
        if self.via {
            Kind::Opaque
        } else {
            own_kind(self.descriptor)
        }
    }

    /// The scalar type of it, if it is one.
    fn scalar(self) -> Option<WireScalar> {
        match self.kind() {
            Kind::Scalar(scalar) => Some(scalar),
            _ => None,
        }
    }

    /// Whether the two are one type.
    fn same(self, other: Self) -> bool {
        self.via == other.via && (self.descriptor.type_id)() == (other.descriptor.type_id)()
    }
}

/// The arm of an untagged enum the reader takes a JSON value as, as untagged-enum
/// deserialisation chooses it, without building the typed value:
/// - an object: the arms that read an object (struct variants, and newtype variants around a
///   named struct or a map) are the candidates; each key, in document order, that some
///   remaining candidate has narrows the candidates to those having it, and the first time one
///   candidate is left it is the arm; a key no remaining candidate has
///   is ignored. When the remaining candidates give the key fields of different types and its
///   value is a scalar, they are narrowed further to those whose field type takes the value best
///   (`scalar_narrowing`); when none takes it, the first object arm is read. When
///   no key singles one out, the first object arm is the arm;
/// - an array: the first list arm;
/// - a scalar: no members to walk.
///
/// Residual uncertainty: a map arm is taken to have no keys, flattened fields and
/// `alias` are matched as `find_field` matches them, and a newtype around an `Option` or a
/// pointer is not an object arm; these follow the untagged-enum rules and are not confirmed against
/// every input.
pub(crate) fn untagged_arm(variants: &'static [Variant], json: &Value) -> Option<usize> {
    if json.is_array() {
        return variants.iter().position(|v| {
            payload_type(v).is_some_and(|ty| {
                matches!(see_through(ty).kind(), Kind::List(_) | Kind::Array { .. })
            })
        });
    }
    let object = json.as_object()?;
    let arms: Vec<(usize, ObjectArm)> = variants
        .iter()
        .enumerate()
        .filter_map(|(index, variant)| match object_fields(variant) {
            ObjectArm::None => None,
            arm => Some((index, arm)),
        })
        .collect();
    let first = arms.first()?.0;
    let mut candidates: Vec<&(usize, ObjectArm)> = arms.iter().collect();
    for (key, member) in object {
        let with_key: Vec<&(usize, ObjectArm)> = candidates
            .iter()
            .copied()
            .filter(|(_, arm)| match arm {
                ObjectArm::Fields(fields) => {
                    !matches!(find_field(fields, key.as_str()), Lookup::Unknown)
                }
                ObjectArm::Map | ObjectArm::None => false,
            })
            .collect();
        if with_key.is_empty() {
            continue;
        }
        candidates = with_key;
        if let [(index, _)] = candidates.as_slice() {
            return Some(*index);
        }
        if let Some(taking) = scalar_narrowing(&candidates, key.as_str(), member) {
            candidates.retain(|(_, arm)| {
                key_type(arm, key.as_str()).is_some_and(|ty| taking.iter().any(|t| t.same(ty)))
            });
            match candidates.as_slice() {
                [] => return Some(first), // no candidate fits
                [(index, _)] => return Some(*index),
                _ => {}
            }
        }
    }
    Some(first)
}

/// When the candidates' fields for `key` have more than one type and the member is a
/// scalar, the field types that take it best: the best match quality (0 exact, 1 a string parsed
/// into a number or bool), then the lowest specificity score (`u8` before `u32` before `u64`).
/// `None` when the key is not ambiguous or the member is an object or array (every candidate
/// is kept). An empty list means no candidate takes the value.
fn scalar_narrowing(
    candidates: &[&(usize, ObjectArm)],
    key: &str,
    member: &Value,
) -> Option<Vec<Ty>> {
    let mut types: Vec<Ty> = Vec::new();
    for (_, arm) in candidates {
        if let Some(ty) = key_type(arm, key)
            && !types.iter().any(|t| t.same(ty))
        {
            types.push(ty);
        }
    }
    if types.len() < 2 {
        return None;
    }
    let scalar = Scalar::of(member)?;
    let rated: Vec<(Ty, u8, u64)> = types
        .into_iter()
        .filter_map(|ty| {
            scalar
                .match_quality(ty)
                .map(|quality| (ty, quality, specificity_score(ty)))
        })
        .collect();
    let Some(quality) = rated.iter().map(|(_, q, _)| *q).min() else {
        return Some(Vec::new());
    };
    let score = rated
        .iter()
        .filter(|(_, q, _)| *q == quality)
        .map(|(_, _, s)| *s)
        .min();
    Some(
        rated
            .into_iter()
            .filter(|(_, q, s)| *q == quality && Some(*s) == score)
            .map(|(ty, _, _)| ty)
            .collect(),
    )
}

/// The type of the field an object arm reads `key` into (a flattened struct's field included).
fn key_type(arm: &ObjectArm, key: &str) -> Option<Ty> {
    fn in_fields(fields: &'static [Field], key: &str) -> Option<Ty> {
        match find_field(fields, key) {
            Lookup::Field(field) => Some(Ty::of_field(field)),
            Lookup::Flattened(..) => fields
                .iter()
                .filter(|f| f.flatten && !f.skip_read)
                .find_map(|f| in_fields(struct_fields(Ty::of_field(f))?, key)),
            Lookup::Unknown => None,
        }
    }
    match arm {
        ObjectArm::Fields(fields) => in_fields(fields, key),
        ObjectArm::Map | ObjectArm::None => None,
    }
}

/// A JSON scalar as the parser hands it to the arm choice.
pub(crate) enum Scalar<'v> {
    Null,
    Bool,
    /// A non-negative integer token.
    U64(u64),
    /// A negative integer token.
    I64,
    /// A real token, or an integer token past 64 bits: the parser reads that as the double it
    /// spells (`json/read.rs`).
    F64,
    /// A string.
    Str(Cow<'v, str>),
}

impl<'v> Scalar<'v> {
    /// The scalar `value` is, or `None` for an object or array.
    pub(super) fn of(value: &'v Value) -> Option<Self> {
        if value.is_null() {
            return Some(Self::Null);
        }
        if value.as_bool().is_some() {
            return Some(Self::Bool);
        }
        if let Some(text) = value.as_str() {
            return Some(Self::Str(Cow::Borrowed(text)));
        }
        let number = value.as_number()?;
        Some(if number.is_float() {
            Self::F64
        } else if let Some(u) = number.as_u64() {
            Self::U64(u)
        } else if number.as_i64().is_some() {
            Self::I64
        } else {
            // An integer past 64 bits: no text read by the parser gives one.
            Self::F64
        })
    }

    /// 0 for a direct match, 1 for a string that
    /// parses into the type, `None` when the type does not take the value. Only primitive scalar
    /// types take a scalar (an `Option` takes only `null`; a struct or proxied type none).
    fn match_quality(&self, ty: Ty) -> Option<u8> {
        use WireScalar as T;
        let Some(scalar) = ty.scalar() else {
            return (matches!(self, Self::Null) && matches!(ty.kind(), Kind::Option(_)))
                .then_some(0);
        };
        let takes = match self {
            Self::Null => matches!(scalar, T::Unit),
            Self::Bool => matches!(scalar, T::Bool),
            Self::F64 => matches!(scalar, T::F32 | T::F64),
            // An unsigned token: any unsigned type, a signed one it fits.
            Self::U64(u) => match scalar {
                T::U8 | T::U16 | T::U32 | T::U64 | T::U128 | T::Usize => true,
                T::I8 => i8::try_from(*u).is_ok(),
                T::I16 => i16::try_from(*u).is_ok(),
                T::I32 => i32::try_from(*u).is_ok(),
                T::I64 | T::I128 | T::Isize => i64::try_from(*u).is_ok(),
                _ => false,
            },
            // A negative token: any signed type (no range is checked), no unsigned one.
            Self::I64 => matches!(
                scalar,
                T::I8 | T::I16 | T::I32 | T::I64 | T::I128 | T::Isize
            ),
            Self::Str(text) => {
                if matches!(scalar, T::String | T::Char) {
                    return Some(0);
                }
                return parses(scalar, text).then_some(1);
            }
        };
        takes.then_some(0)
    }
}

/// Whether the type's `FromStr` (the parse function for these scalars) takes `text`.
fn parses(scalar: WireScalar, text: &str) -> bool {
    use WireScalar as T;
    match scalar {
        T::Bool => text.parse::<bool>().is_ok(),
        T::F32 => text.parse::<f32>().is_ok(),
        T::F64 => text.parse::<f64>().is_ok(),
        T::U8 => text.parse::<u8>().is_ok(),
        T::U16 => text.parse::<u16>().is_ok(),
        T::U32 => text.parse::<u32>().is_ok(),
        T::U64 => text.parse::<u64>().is_ok(),
        T::U128 => text.parse::<u128>().is_ok(),
        T::Usize => text.parse::<usize>().is_ok(),
        T::I8 => text.parse::<i8>().is_ok(),
        T::I16 => text.parse::<i16>().is_ok(),
        T::I32 => text.parse::<i32>().is_ok(),
        T::I64 => text.parse::<i64>().is_ok(),
        T::I128 => text.parse::<i128>().is_ok(),
        T::Isize => text.parse::<isize>().is_ok(),
        // `()` and the types no field of a pack document has.
        _ => false,
    }
}

/// Lower is a narrower type.
fn specificity_score(ty: Ty) -> u64 {
    use WireScalar as T;
    match ty.scalar() {
        Some(T::U8 | T::I8) => 8,
        Some(T::U16 | T::I16) => 16,
        Some(T::U32 | T::I32 | T::F32) => 32,
        Some(T::U64 | T::I64 | T::F64 | T::Usize | T::Isize) => 64,
        Some(T::U128 | T::I128) => 128,
        _ => 1000,
    }
}

/// What an arm reads a JSON object as.
enum ObjectArm {
    /// A struct (a struct variant, or a newtype variant around a named struct).
    Fields(&'static [Field]),
    /// A map.
    Map,
    /// Not an object.
    None,
}

/// How a variant is classified for object input:
/// `Struct`, or `NewtypeStruct` for a newtype around a named struct or a map).
fn object_fields(variant: &'static Variant) -> ObjectArm {
    if variant.form == Form::Named {
        return ObjectArm::Fields(variant.fields);
    }
    let Some(payload) = payload_type(variant) else {
        return ObjectArm::None;
    };
    if payload.via {
        return ObjectArm::None;
    }
    if matches!(payload.kind(), Kind::Map { .. }) {
        return ObjectArm::Map;
    }
    struct_fields(payload).map_or(ObjectArm::None, ObjectArm::Fields)
}

/// The payload type of a newtype variant.
fn payload_type(variant: &'static Variant) -> Option<Ty> {
    match variant.fields {
        [field] if variant.form != Form::Named => Some(Ty::of_field(field)),
        _ => None,
    }
}

/// `ty` without `Option` and pointers.
fn see_through(mut ty: Ty) -> Ty {
    loop {
        ty = match ty.kind() {
            Kind::Option(link) | Kind::Pointer(link) => Ty {
                descriptor: link(),
                via: false,
            },
            _ => return ty,
        };
    }
}

/// The arm of an untagged enum that reads a scalar token ([`choose_scalar_arm`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScalarArm {
    /// `null` or a unit variant's name: the enum's unit variant reads it.
    Unit,
    /// The newtype variant `index`, around a type with a declared scalar type (`declared`) or
    /// an enum of unit variants.
    Arm { index: usize, declared: bool },
    /// No arm takes the token under the profile: a type error at the enum.
    Refused,
    /// No newtype variant reads a scalar.
    None,
}

/// The arm of an untagged enum that reads the scalar `token`, as the pre-pass chooses it under
/// `rules` (the scalar pre-pass's rule, with the arm the read itself takes under `ConvertAndTell`
/// named even where it has no declared scalar type).
pub(crate) fn choose_scalar_arm(
    variants: &'static [Variant],
    token: Token<'_>,
    rules: ScalarRules,
) -> ScalarArm {
    if matches!(token, Token::Null) && variants.iter().any(|v| v.fields.is_empty()) {
        return ScalarArm::Unit;
    }
    if let Token::Str(text) = token
        && variants
            .iter()
            .any(|v| v.fields.is_empty() && v.name == text)
    {
        return ScalarArm::Unit;
    }
    // The newtype variants a scalar is read as, with the
    // declared type of each that has one.
    let arms: Vec<(usize, Ty, Option<Declared>)> = variants
        .iter()
        .enumerate()
        .filter_map(|(index, variant)| {
            let payload = see_through_pointer(payload_type(variant)?);
            let scalar = payload.scalar();
            (scalar.is_some() || is_unit_enum(payload))
                .then(|| (index, payload, scalar.and_then(Declared::of)))
        })
        .collect();
    if rules.scalars == Scalars::ConvertAndTell {
        let json = token_value(token);
        let Some(scalar) = Scalar::of(&json) else {
            return ScalarArm::None;
        };
        let chosen = arms
            .iter()
            .find(|(_, payload, _)| scalar.match_quality(*payload).is_some())
            .or_else(|| arms.first());
        return chosen.map_or(ScalarArm::None, |(index, _, declared)| ScalarArm::Arm {
            index: *index,
            declared: declared.is_some(),
        });
    }
    let arm_rules = rules.with_scalars(Scalars::Strict);
    let takes =
        |declared: Declared| !matches!(judge(declared, token, arm_rules), Verdict::Refused(_));
    if let Some((index, _, _)) = arms
        .iter()
        .find(|(_, _, declared)| declared.is_some_and(takes))
    {
        return ScalarArm::Arm {
            index: *index,
            declared: true,
        };
    }
    if !arms.is_empty() && arms.iter().all(|(_, _, declared)| declared.is_some()) {
        return ScalarArm::Refused;
    }
    // An arm around a unit enum, which the token is read into: its own read words it.
    arms.first()
        .map_or(ScalarArm::None, |(index, _, _)| ScalarArm::Arm {
            index: *index,
            declared: false,
        })
}

/// The value of a scalar token, for the scalar matching of the untagged read.
fn token_value(token: Token<'_>) -> Value {
    match token {
        Token::Null => Value::NULL,
        Token::Bool(b) => Value::from(b),
        Token::UInt(u) => Value::from(u),
        Token::Int(i) => Value::from(i),
        Token::Real(x) => Value::from(x),
        Token::Str(text) => Value::from(text),
    }
}

/// `ty` without pointers.
fn see_through_pointer(mut ty: Ty) -> Ty {
    while let Kind::Pointer(link) = ty.kind() {
        ty = Ty {
            descriptor: link(),
            via: false,
        };
    }
    ty
}

/// An enum of unit variants only, which is read from a scalar.
fn is_unit_enum(ty: Ty) -> bool {
    match ty.kind() {
        Kind::Enum(en) => en.variants.iter().all(|v| v.fields.is_empty()),
        _ => false,
    }
}

/// Where a JSON key goes among a struct's fields.
pub(crate) enum Lookup {
    /// To this field.
    Field(&'static Field),
    /// Into this flattened field: a struct one of whose fields takes the key, or a map.
    Flattened(&'static Field),
    /// Nowhere.
    Unknown,
}

pub(crate) fn find_field(fields: &'static [Field], key: &str) -> Lookup {
    for field in fields {
        if field.skip_read {
            continue;
        }
        if field.flatten {
            let ty = Ty::of_field(field);
            let takes = match ty.kind() {
                Kind::Map { .. } => true,
                _ => struct_fields(ty)
                    .is_some_and(|inner| !matches!(find_field(inner, key), Lookup::Unknown)),
            };
            if takes {
                return Lookup::Flattened(field);
            }
            continue;
        }
        if field.name == key || field.aliases.contains(&key) {
            return Lookup::Field(field);
        }
    }
    Lookup::Unknown
}

/// The named fields of a struct type.
pub(crate) fn struct_fields(ty: Ty) -> Option<&'static [Field]> {
    match ty.kind() {
        Kind::Struct(item) => Some(item.fields),
        // A tuple is described as a struct of fields named by position: an object arm no
        // key of an object takes.
        Kind::Tuple(_) => Some(&[]),
        _ => None,
    }
}
