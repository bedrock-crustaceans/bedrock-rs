//! The rules of a field's keys: the forced declarations of its value (`validate_field`), the
//! rules of its read (`validate_read`), and those of a tuple struct's elements.

use syn::Error;

use crate::ir::{ContainerAttrs, Field, LimitDecl, ty};

/// The refusals of a field's bound rules: a code for a side the field has no bound on, `kept`
/// with nothing to keep.
fn validate_bound_rules(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let low = info.side_bound(true).is_some();
    let high = info.side_bound(false).is_some();
    for (given, present, word) in [
        (&attrs.low_code, low, "a low bound (`min` or `above`)"),
        (&attrs.high_code, high, "a high bound (`max` or `below`)"),
    ] {
        if let Some((_, span)) = given
            && !present
        {
            errors.push(Error::new(
                *span,
                format!("this code is what a broken bound is told as: the field needs {word}"),
            ));
        }
    }
    if let Some(span) = attrs.kept
        && !(low || high)
    {
        errors.push(Error::new(
            span,
            "`kept` says the game keeps a value that breaks a bound: the field states \
             none",
        ));
    }
}

/// The forced declarations of one field, among `all` the fields of its struct or variant.
pub(super) fn validate_field(info: &Field, all: &[&Field], errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    if info.option.is_some()
        && let Some(default) = &attrs.default
    {
        let message = if default.value.is_some() {
            "an `Option` field keeps absence: `default = ..` would fill `Some(..)` on read \
             and write it back; drop it, and state what absence stands for with \
             `fallback = ..`"
        } else {
            "an `Option` field is `None` when absent without `default`: drop it \
             (`fallback = ..` states what absence stands for)"
        };
        errors.push(Error::new(default.span, message));
    }
    if info.option.is_none()
        && let Some((_, span)) = &attrs.fallback
    {
        errors.push(Error::new(
            *span,
            "`fallback` is what an absent `Option` stands for: a plain field states its \
             default with `default = ..`",
        ));
    }
    if let Some(span) = attrs.required
        && info.option.is_none()
    {
        errors.push(Error::new(
            span,
            "`required` is for an `Option` field the document must write: a plain field \
             is required already",
        ));
    }
    if let Some(span) = attrs.foreign_event
        && !ty::is_event_trigger(info.ty)
    {
        errors.push(Error::new(
            span,
            "`foreign_event` marks a field holding an `EventTrigger` (or an `Option`, \
             `Vec` or map of them)",
        ));
    }
    validate_bound_rules(info, errors);
    match (&attrs.molang, &attrs.molang_with) {
        (Some(_), Some((_, span))) => errors.push(Error::new(
            *span,
            "`molang` and `molang_with` both say how the field is walked: keep one",
        )),
        (Some((_, span)), None) if ty::is_plain_value(info.ty) => errors.push(Error::new(
            *span,
            "`molang` names the spec of a Molang field, or the default spec of a nested \
             walk, and this field holds a plain value: a hand walk is `molang_with`",
        )),
        _ => {}
    }
    if let Some(era) = attrs.eras.iter().find(|era| era.molang.is_some()) {
        if attrs.molang_with.is_some() {
            errors.push(Error::new(
                era.span,
                "an era's `molang` names the spec of the derived walk, and the field is walked \
                 by its `molang_with`",
            ));
        } else if ty::is_plain_value(info.ty) {
            errors.push(Error::new(
                era.span,
                "an era's `molang` names the spec of a Molang field, or the default spec of a \
                 nested walk, and this field holds a plain value",
            ));
        }
    }
    for bound in &attrs.bounds {
        if let LimitDecl::Field(other) = &bound.limit {
            if *other == info.rust {
                errors.push(Error::new(
                    other.span(),
                    format!(
                        "`{}` names the field itself: a bound compares with a number or \
                         another field",
                        bound.op.key()
                    ),
                ));
            } else if !all.iter().any(|f| *other == f.rust) {
                errors.push(Error::new(
                    other.span(),
                    format!(
                        "no field `{other}` in this struct for `{}` to compare with",
                        bound.op.key()
                    ),
                ));
            }
        }
    }
}

/// The refusals of the read's keys: `read_with` on a flattened field or on the field that holds
/// the unknown members; a code or `finite` where the field has no member of its own to read,
/// `missing` on a field that is never missing, `finite` on a field that holds no float; a
/// list's keys on a field that is no `Vec` or that has its own read; `or_kept` on a field that
/// is no `Option`.
pub(super) fn validate_read(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let held = info.value_ty();
    if let Some(span) = attrs.iterated {
        if ty::name(held).is_none_or(|name| name != "Vec") {
            errors.push(Error::new(
                span,
                "`iterated` reads a list: a `Vec` field (or an `Option` of one)",
            ));
        } else if attrs.read_with.is_some() {
            errors.push(Error::new(
                span,
                "a field with `read_with` is read by its function, which reads the list \
                 its own way",
            ));
        }
    }
    validate_drop(info, errors);
    validate_keys(info, errors);
    validate_members(info, errors);
    validate_option_keys(info, errors);
    validate_reads_absent(info, errors);
    validate_eras(info, errors);
    let ruled = [
        &attrs.wrong_type,
        &attrs.missing,
        &attrs.invalid,
        &attrs.negative,
    ]
    .into_iter()
    .find_map(|code| code.as_ref().map(|(_, span)| *span))
    .or(attrs.finite);
    if let Some(span) = ruled.filter(|_| attrs.flatten || !info.taken()) {
        errors.push(Error::new(
            span,
            "a member's code or rule is for a field that reads one member: a flattened field \
             or an `UnknownMembers` one has none",
        ));
    }
    if let Some((_, span)) = &attrs.missing
        && ((info.option.is_some() && attrs.required.is_none()) || attrs.default.is_some())
    {
        errors.push(Error::new(
            *span,
            "`missing` words a member the document must write: an `Option` field \
             (without `required`) or one with a `default` is never missing",
        ));
    }
    if let Some(span) = attrs.finite
        && !ty::name(held).is_some_and(|name| name == "f32" || name == "f64")
    {
        errors.push(Error::new(
            span,
            "`finite` applies to an `f32` or `f64` field (or an `Option` of one)",
        ));
    }
    validate_read_with(info, errors);
}

/// The refusals of a field's own read: `read_with` on a field that reads no one member (a
/// flattened one, an `UnknownMembers` one), `read_beside` there or beside a `read_with`.
fn validate_read_with(info: &Field, errors: &mut Vec<Error>) {
    if let Some((_, span)) = &info.attrs.read_with {
        if info.attrs.flatten {
            errors.push(Error::new(
                *span,
                "`read_with` reads one member: a flattened field has none, its struct's \
                 own read takes its members from the owner's object",
            ));
        } else if !info.taken() {
            errors.push(Error::new(
                *span,
                "`read_with` reads one member: an `UnknownMembers` field holds the \
                 members no field takes",
            ));
        }
    }
    if let Some((_, span)) = &info.attrs.read_beside
        && (info.attrs.read_with.is_some() || info.attrs.flatten || !info.taken())
    {
        errors.push(Error::new(
            *span,
            "`read_beside` is a member's read given its object: a field with its own \
             `read_with`, a flattened field and an `UnknownMembers` field have none",
        ));
    }
}

/// The refusals of the keys of an `Option` field: `reads_null`, `absent_with`, `if_kind` and
/// `or_kept` on a field that is no `Option` or is flattened (`absent_with` also with `required`
/// or `reads_null`).
fn validate_option_keys(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let plain = info.option.is_none() || attrs.flatten;
    if let Some(span) = attrs.reads_null
        && plain
    {
        errors.push(Error::new(
            span,
            "`reads_null` reads a `null` as a value: an `Option` field",
        ));
    }
    if let Some((_, span)) = &attrs.absent_with
        && (plain || attrs.required.is_some() || attrs.reads_null.is_some())
    {
        errors.push(Error::new(
            *span,
            "`absent_with` gives the value of a member the object lacks: an `Option` \
             field the document may leave out (not `required`, not `reads_null`)",
        ));
    }
    if let Some(span) = attrs.if_kind
        && plain
    {
        errors.push(Error::new(
            span,
            "`if_kind` reads a member of another kind as absent: an `Option` field",
        ));
    }
    if let Some((_, span)) = attrs.or_kept
        && plain
    {
        errors.push(Error::new(
            span,
            "`or_kept` leaves the field `None` where its value fails: an `Option` field",
        ));
    }
}

/// The refusals of `reads_absent` beside the other reads of an absent member: with
/// `read_beside` (the absent member would be read by the type, not by the function) and with
/// `absent_with` (both would read it).
fn validate_reads_absent(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let Some(span) = attrs.reads_absent else {
        return;
    };
    if attrs.read_beside.is_some() {
        errors.push(Error::new(
            span,
            "`reads_absent` reads an absent member by the field's `read_with` or its \
             type: a `read_beside` field's function is not called for it",
        ));
    }
    if attrs.absent_with.is_some() {
        errors.push(Error::new(
            span,
            "`reads_absent` and `absent_with` both give the value of a member \
             the object lacks: keep one",
        ));
    }
}

/// The refusals of `members`: a field that shares its owner's object or holds its
/// unknown members, a key that words or shapes one member of the field's own name, and a field
/// with no value for an object that writes none of its members (no `default`, no `Option`).
fn validate_members(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let Some((_, span)) = &attrs.members else {
        return;
    };
    let one_member = attrs.flatten
        || !info.taken()
        || attrs.alias.is_some()
        || attrs.since_format.is_some()
        || attrs.or_kept.is_some()
        || attrs.reads_null.is_some()
        || attrs.required.is_some()
        || attrs.iterated.is_some()
        || attrs.drop.is_some()
        || attrs.keys.is_some()
        || attrs.finite.is_some()
        || [
            &attrs.wrong_type,
            &attrs.missing,
            &attrs.invalid,
            &attrs.negative,
        ]
        .iter()
        .any(|code| code.is_some());
    if one_member {
        errors.push(Error::new(
            *span,
            "`members` feeds the field from several members, which its type's \
             `FromMembers` (or its `read_with`) reads: a key of one member of the field's own \
             name (`alias`, `since_format`, `or_kept`, `reads_null`, `required`, a list's or a \
             code's), `flatten` and an `UnknownMembers` field have none",
        ));
    } else if info.option.is_none() && attrs.default.is_none() {
        errors.push(Error::new(
            *span,
            "a field fed by `members` is handed its value for a document that writes \
             none of them: give it a `default` (or make it an `Option`)",
        ));
    }
}

/// The refusals of `era`: a field with no member of its own name (flattened, fed by
/// several members, the one that holds the unknown members).
fn validate_eras(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let Some(era) = attrs.eras.first() else {
        return;
    };
    if attrs.flatten || !info.taken() || attrs.members.is_some() {
        errors.push(Error::new(
            era.span,
            "`era` words one member of the field's own name: a flattened field, one fed \
             by `members` and an `UnknownMembers` field have none",
        ));
    }
}

/// The refusals of `drop`: a field that is no list, or one with its own read.
fn validate_drop(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    let Some(span) = attrs.drop else {
        return;
    };
    if ty::name(info.value_ty()).is_none_or(|name| name != "Vec") {
        errors.push(Error::new(
            span,
            "`drop` reads a list: a `Vec` field (or an `Option` of one)",
        ));
    } else if attrs.read_with.is_some() {
        errors.push(Error::new(
            span,
            "a field with `read_with` is read by its function, which reads the list its \
             own way",
        ));
    }
}

/// The refusals of `keys`: a field that is no map, or one with its own read.
fn validate_keys(info: &Field, errors: &mut Vec<Error>) {
    let attrs = &info.attrs;
    if let Some((_, span)) = &attrs.keys {
        if ty::map_values(info.value_ty()).is_none() {
            errors.push(Error::new(
                *span,
                "`keys` is the rule of a map's member names: an `IndexMap<String, V>` \
                 field (or an `Option` of one)",
            ));
        } else if attrs.read_with.is_some() {
            errors.push(Error::new(
                *span,
                "a field with `read_with` is read by its function, which reads the \
                 names its own way",
            ));
        }
    }
}

/// The refusals of a tuple struct's fields (`fields`, every one; `read`, those not `skip`),
/// each read from the element at its place: no field that would move the places (`skip`) or
/// names a member (`flatten`, `rename`, `alias`, an `UnknownMembers` field), none of the keys
/// about a member's presence; under `arity` each field says what a missing element is
/// (an `Option`, or a `default`).
pub(super) fn validate_positional(
    fields: &[Field],
    container: &ContainerAttrs,
    read: &[&Field],
    errors: &mut Vec<Error>,
) {
    for field in fields.iter().filter(|field| field.attrs.skipped()) {
        errors.push(Error::new_spanned(
            field.syn,
            "a tuple struct reads each field from the element at its place: a `skip` field \
             would move the places of the ones after it",
        ));
    }
    for info in read {
        let attrs = &info.attrs;
        let named =
            attrs.flatten || attrs.rename.is_some() || attrs.alias.is_some() || !info.taken();
        let presence = [
            attrs.or_kept.map(|(_, span)| span),
            attrs.reads_null,
            attrs.required,
            attrs.missing.as_ref().map(|(_, span)| *span),
            attrs.stored.filter(|_| attrs.since_format.is_some()),
            attrs.eras.first().map(|era| era.span),
        ]
        .into_iter()
        .flatten()
        .next();
        if named {
            errors.push(Error::new_spanned(
                info.ty,
                "a tuple struct's field is the element at its place: it has no member name to \
                 rename, alias or flatten, and no unknown members",
            ));
        }
        if let Some(span) = presence {
            errors.push(Error::new(
                span,
                "a tuple struct's element is there by its array's length: `or_kept`, \
                 `reads_null`, `required`, `missing`, `since_format` and `era` are about a member",
            ));
        }
        let object_keys = [
            ("guard", attrs.guard.as_ref().map(|(_, span)| *span)),
            ("ends", attrs.ends),
            ("scope", attrs.scope),
            ("if_kind", attrs.if_kind),
            (
                "absent_with",
                attrs.absent_with.as_ref().map(|(_, span)| *span),
            ),
            ("reads_absent", attrs.reads_absent),
            (
                "read_beside",
                attrs.read_beside.as_ref().map(|(_, span)| *span),
            ),
            ("members", attrs.members.as_ref().map(|(_, span)| *span)),
        ];
        for (key, span) in object_keys {
            if let Some(span) = span {
                errors.push(Error::new(
                    span,
                    format!(
                        "a tuple struct's field is the element at its place, read by the \
                         array: `{key}` is about a member of an object, which it is not"
                    ),
                ));
            }
        }
        if container.arity.is_some() && info.option.is_none() && attrs.default.is_none() {
            errors.push(Error::new_spanned(
                info.ty,
                "under `arity` an element the array lacks is absent: the field is an \
                 `Option` or has a `default`",
            ));
        }
    }
}
