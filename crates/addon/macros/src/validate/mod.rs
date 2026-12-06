//! The one validation pass: every rule a derive holds its model to, before any emitter runs.
//! It walks the model in the order the derives have always reported in (the container, then
//! its fields or variants, each node's placement first, then what its values gave when they
//! were read, then the rules about it), so every error of the input is told at once, in the
//! order it is written.

mod components;
mod fields;

use syn::{Error, Fields, GenericParam, Result};

use crate::ir::attrs::KeyKind;
use crate::ir::{
    Body, ContainerAttrs, Entry, Enum, Field, Item, LimitDecl, Mode, Place, Repr, Struct, Variant,
    ty,
};

/// The model's errors, all of them, or `Ok`.
pub(crate) fn validate(item: &Item, mode: Mode) -> Result<()> {
    let mut errors = Vec::new();
    match mode {
        Mode::Schema => schema(item, &mut errors),
        Mode::Json => json(item, "Json", &mut errors),
        Mode::Molang => json(item, "MolangFields", &mut errors),
        Mode::Components => components::validate(item, &mut errors),
    }
    match errors.into_iter().reduce(|mut all, next| {
        all.combine(next);
        all
    }) {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// The add-on keys `#[derive(Json)]` reads: the constraints on a value its JSON states alone
/// (the bounds, the lengths, the step) and the value an absent member stands for. Every other
/// add-on key is an add-on fact or a rule of the add-on's read.
const JSON_KEYS: &[&str] = &[
    "fallback",
    "min",
    "max",
    "above",
    "below",
    "multiple_of",
    "min_len",
    "max_len",
];

/// The refusals of a transparent newtype whose field is not written, and of two ways of writing
/// one value: a container's or a field's `via` beside its `write_with`, and `omit_empty` beside
/// `skip_write_if`.
fn writers(item: &Item, errors: &mut Vec<Error>) {
    let attrs = &item.attrs;
    let mut nodes = vec![(
        attrs.via.is_some() && attrs.write_with.is_some(),
        false,
        &attrs.entries,
    )];
    if attrs.transparent
        && let Body::Struct(data) = &item.body
        && data.fields.iter().all(|field| field.attrs.unwritten())
        && let Some(field) = data.fields.first()
    {
        errors.push(Error::new_spanned(
            field.syn,
            "a transparent newtype writes its field: this one is `skip` or `skip_write`, so the \
             type would write no value",
        ));
    }
    let fields: Vec<&Field> = match &item.body {
        Body::Struct(data) => data.fields.iter().collect(),
        Body::Enum(data) => data.variants.iter().flat_map(|v| &v.fields).collect(),
    };
    for field in fields {
        let attrs = &field.attrs;
        nodes.push((
            attrs.via.is_some() && attrs.write_with.is_some(),
            attrs.omit_empty && attrs.skip_write_if.is_some(),
            &attrs.entries,
        ));
    }
    for (via_and_with, omit_and_if, entries) in nodes {
        let at = |key: &str| entries.iter().find(|e| e.shape_key() == Some(key));
        if via_and_with && let Some(entry) = at("write_with") {
            errors.push(Error::new(
                entry.span,
                "`via` and `write_with` both say how the value is written: keep one",
            ));
        }
        if omit_and_if && let Some(entry) = at("omit_empty") {
            errors.push(Error::new(
                entry.span,
                "`omit_empty` and `skip_write_if` both say when the member is left out: keep one",
            ));
        }
    }
}

/// `#[derive(Json)]` and `#[derive(MolangFields)]`, `derive` by name: every add-on key at its key; with none, the placement of the JSON keys
/// and what their values gave.
fn json(item: &Item, derive: &str, errors: &mut Vec<Error>) {
    type Node<'n> = (&'n [Entry], Place, &'n [Error]);
    fn of_fields<'n>(fields: &'n [Field<'_>], nodes: &mut Vec<Node<'n>>) {
        for field in fields {
            nodes.push((&field.attrs.entries, Place::Field, &field.attrs.errors));
        }
    }
    let (place, variant_place) = places(item);
    let mut nodes: Vec<Node> = vec![(&item.attrs.entries, place, &item.attrs.errors)];
    match &item.body {
        Body::Struct(data) => of_fields(&data.fields, &mut nodes),
        Body::Enum(data) => {
            for variant in &data.variants {
                nodes.push((&variant.attrs.entries, variant_place, &variant.attrs.errors));
                of_fields(&variant.fields, &mut nodes);
            }
        }
    }
    for entry in nodes.iter().flat_map(|(entries, ..)| entries.iter()) {
        if let Some(key) = entry.addon_key()
            && !JSON_KEYS.contains(&key)
        {
            errors.push(Error::new(
                entry.span,
                format!(
                    "`{key}` is an add-on key, which `#[derive({derive})]` does not read: derive \
                     `Schema` for it"
                ),
            ));
        }
    }
    if derive == "Json" {
        sibling_bounds(item, errors);
    }
    if !errors.is_empty() {
        return;
    }
    for (entries, place, parsed) in nodes {
        placement(entries, place, errors);
        errors.extend(parsed.iter().cloned());
    }
    writers(item, errors);
}

/// A bound that names a sibling field, which `#[derive(Json)]` refuses: the value it compares
/// with is read from the document and held by the add-on's read, which a JSON-only crate has not.
fn sibling_bounds(item: &Item, errors: &mut Vec<Error>) {
    let fields: Vec<&Field> = match &item.body {
        Body::Struct(data) => data.fields.iter().collect(),
        Body::Enum(data) => data.variants.iter().flat_map(|v| &v.fields).collect(),
    };
    for bound in fields.iter().flat_map(|field| &field.attrs.bounds) {
        if let LimitDecl::Field(sibling) = &bound.limit {
            errors.push(Error::new(
                bound.span,
                format!(
                    "a bound that names the field `{sibling}` is an add-on bound, which \
                     `#[derive(Json)]` does not read: use a number, or derive `Schema`"
                ),
            ));
        }
    }
}

/// Where the item's attributes and its variants' stand.
fn places(item: &Item) -> (Place, Place) {
    match &item.body {
        Body::Struct(_) => (Place::Struct, Place::Variant),
        Body::Enum(data) => match data.repr {
            Repr::Names => (Place::Enum, Place::Variant),
            Repr::Untagged => (Place::Untagged, Place::UntaggedVariant),
            _ => (Place::Tagged, Place::TaggedVariant),
        },
    }
}

/// `#[derive(Schema)]`.
fn schema(item: &Item, errors: &mut Vec<Error>) {
    for param in &item.input.generics.params {
        if !matches!(param, GenericParam::Type(_)) {
            errors.push(Error::new_spanned(
                param,
                "`#[derive(Schema)]` takes type parameters only: a lifetime or a const parameter \
                 has no JSON form",
            ));
        }
    }
    let (place, _) = places(item);
    container(&item.attrs, place, errors);
    match &item.body {
        Body::Struct(data) => schema_struct(&item.attrs, data, errors),
        Body::Enum(data) => match data.repr {
            Repr::Names => string_enum(item, data, errors),
            Repr::Untagged => untagged(data, errors),
            _ => tagged(&item.attrs, data, errors),
        },
    }
    writers(item, errors);
}

/// A container's placement errors, what its values gave, and the container keys a `Schema`
/// type refuses.
fn container(attrs: &ContainerAttrs, place: Place, errors: &mut Vec<Error>) {
    placement(&attrs.entries, place, errors);
    errors.extend(attrs.errors.iter().cloned());
    if let Some(span) = attrs.default {
        errors.push(Error::new(
            span,
            "a container `default` fills a missing member from the field type's \
             `Default`, not from the field's own: drop it and state each plain field's default \
             with `default = ..` on the field",
        ));
    }
}

/// The fields' placement errors, what their values gave, and an add-on key on a `skip` one.
fn field_attrs(fields: &[Field<'_>], errors: &mut Vec<Error>) {
    for field in fields {
        placement(&field.attrs.entries, Place::Field, errors);
        errors.extend(field.attrs.errors.iter().cloned());
        if field.attrs.skipped()
            && let Some(span) = field.attrs.any_addon_key()
        {
            errors.push(Error::new(
                span,
                "a `skip` field is not read or written: it takes no add-on key",
            ));
        }
    }
}

fn schema_struct(container: &ContainerAttrs, data: &Struct, errors: &mut Vec<Error>) {
    // A tuple struct is an array, each field the element at its place.
    let positional = matches!(data.syn, Fields::Unnamed(_)) && !container.transparent;
    if !positional {
        refuse_tuple_keys(container, errors);
    }
    if positional || container.transparent {
        refuse_object_keys(container, errors);
    }
    field_attrs(&data.fields, errors);
    let read: Vec<&Field> = data.fields.iter().filter(|f| !f.attrs.skipped()).collect();
    for field in &read {
        fields::validate_field(field, &read, errors);
        fields::validate_read(field, errors);
    }
    if positional {
        fields::validate_positional(&data.fields, container, &read, errors);
    }
}

fn string_enum(item: &Item, data: &Enum, errors: &mut Vec<Error>) {
    if let Some(param) = item.input.generics.params.first() {
        errors.push(Error::new_spanned(
            param,
            "a string enum has no type parameters: its variants hold nothing a parameter could \
             stand for",
        ));
    }
    for variant in &data.variants {
        placement(&variant.attrs.entries, Place::Variant, errors);
        errors.extend(variant.attrs.errors.iter().cloned());
    }
}

fn untagged(data: &Enum, errors: &mut Vec<Error>) {
    for variant in &data.variants {
        placement(&variant.attrs.entries, Place::UntaggedVariant, errors);
        errors.extend(variant.attrs.errors.iter().cloned());
        if let Fields::Unnamed(unnamed) = &variant.syn.fields
            && variant.is_tuple()
        {
            errors.push(Error::new_spanned(
                unnamed,
                "a variant of an untagged enum holds one value or named members: a tuple of \
                 several has no JSON form the derive walks",
            ));
            continue;
        }
        field_attrs(&variant.fields, errors);
        let read = variant.read();
        for field in &read {
            fields::validate_field(field, &read, errors);
        }
    }
}

fn tagged(container: &ContainerAttrs, data: &Enum, errors: &mut Vec<Error>) {
    if let Some((_, span)) = &container.content {
        errors.push(Error::new(
            *span,
            "an adjacently tagged enum (`content` beside `tag`) has no derived read: no document \
             of the game writes one",
        ));
    }
    let internal = matches!(data.repr, Repr::Internal(_) | Repr::Adjacent(..));
    if let (false, Some((_, span))) = (internal, &container.tag_with)
        && data
            .variants
            .iter()
            .any(|v| matches!(v.syn.fields, Fields::Unit))
    {
        errors.push(Error::new(
            *span,
            "`tag_with` names the variant of an internally tagged enum (`tag = \"..\"`), \
             or of an externally tagged one flattened into a struct, whose every variant holds a \
             value: a unit variant is named by its string",
        ));
    }
    for variant in &data.variants {
        tagged_shape(variant, internal, errors);
    }
    for variant in &data.variants {
        placement(&variant.attrs.entries, Place::TaggedVariant, errors);
        errors.extend(variant.attrs.errors.iter().cloned());
        if variant.is_tuple() {
            continue;
        }
        field_attrs(&variant.fields, errors);
        let read = variant.read();
        for field in &read {
            fields::validate_field(field, &read, errors);
            fields::validate_read(field, errors);
        }
    }
}

/// The refusals of a tagged enum's variant shapes: a tuple of several values has no JSON form;
/// an internally tagged newtype variant holds a struct (its members sit beside the tag), never
/// a plain value.
fn tagged_shape(variant: &Variant, internal: bool, errors: &mut Vec<Error>) {
    let Fields::Unnamed(unnamed) = &variant.syn.fields else {
        return;
    };
    if unnamed.unnamed.len() != 1 {
        errors.push(Error::new_spanned(
            unnamed,
            "a variant of a tagged enum holds one value or named members: a tuple of several has \
             no JSON form the derive reads",
        ));
    } else if internal && ty::is_plain_value(&unnamed.unnamed[0].ty) {
        errors.push(Error::new_spanned(
            unnamed,
            "a newtype variant of an internally tagged enum holds a struct, whose members sit \
             beside the tag: a plain value has no member to sit there",
        ));
    } else if internal && let Some((_, span)) = &variant.fields[0].attrs.read_with {
        errors.push(Error::new(
            *span,
            "`read_with` reads one member: the struct of an internally tagged newtype \
             variant has none, its members sit beside the tag",
        ));
    }
}

/// The refusals of a tuple struct's keys (`wrong_type`, `arity`) on a struct
/// with named fields.
fn refuse_tuple_keys(container: &ContainerAttrs, errors: &mut Vec<Error>) {
    for (given, key) in [
        (&container.wrong_type, "wrong_type"),
        (&container.arity, "arity"),
    ] {
        if let Some((_, span)) = given {
            errors.push(Error::new(
                *span,
                format!(
                    "a struct's `{key}` is a tuple struct's, an array read by position: \
                     put it on the field it is about"
                ),
            ));
        }
    }
}

/// The refusals of the keys about a struct's object on a struct that reads none: a tuple struct
/// (an array, each field the element at its place) and a transparent newtype (its field's
/// value). Its read has no place to run them, so they would be dropped in silence.
fn refuse_object_keys(container: &ContainerAttrs, errors: &mut Vec<Error>) {
    let (keys, words): (&[&str], &str) = if container.transparent {
        (
            &[
                "after_read",
                "after_members",
                "guard",
                "unknown_with",
                "quiet",
                "unknown",
            ],
            "a transparent newtype reads as its field, with no object of its own",
        )
    } else {
        (
            &["after_members", "guard", "unknown_with", "quiet", "unknown"],
            "a tuple struct is an array read by position, with no object and no unknown members",
        )
    };
    for (key, span) in &container.spans {
        if keys.contains(&key.as_str()) {
            errors.push(Error::new(
                *span,
                format!(
                    "{words}: its read has no place for `{key}`, which is about a \
                     struct's object; put it on the type that reads one"
                ),
            ));
        }
    }
}

/// The keys of a field, the keys of a string enum's container, and the one key of both.
const FIELD_KEYS: &[&str] = &[
    "since_format",
    "since_engine",
    "until_engine",
    "fallback",
    "min",
    "max",
    "above",
    "below",
    "multiple_of",
    "molang",
    "molang_with",
    "read_with",
    "absent_with",
    "read_beside",
    "check_with",
    "min_len",
    "max_len",
    "foreign_event",
    "required",
    "wrong_type",
    "missing",
    "invalid",
    "finite",
    "iterated",
    "drop",
    "ends",
    "if_kind",
    "reads_null",
    "scope",
    "reads_absent",
    "or_kept",
    "low_code",
    "high_code",
    "kept",
    "negative",
    "keys",
    "members",
    "read_by",
    "getter",
    "era",
];
const ENUM_KEYS: &[&str] = &["order", "string_only"];
/// The keys of a struct alone.
const STRUCT_KEYS: &[&str] = &[
    "rule",
    "after_read",
    "after_members",
    "quiet",
    "trigger",
    "arity",
    "unknown_with",
];

/// The keys among `entries` that are no key, or do not belong at `place`.
fn placement(entries: &[Entry], place: Place, errors: &mut Vec<Error>) {
    for entry in entries {
        let key = &entry.key;
        let message = match entry.kind {
            KeyKind::Unknown if key.is_empty() => Some(
                "`#[schema(..)]` takes a list of keys, as in `#[schema(rename = \"a\", min = 0)]`"
                    .to_owned(),
            ),
            KeyKind::Unknown => Some(format!("`{key}` is not a key of `#[schema(..)]`")),
            // A key written with a longer path (`crate::schema::min`, the old spelling) would
            // read as the key alone: the derive refuses it rather than drop the path in
            // silence.
            KeyKind::Pathed => Some(format!(
                "write the key as `{key}`: the derive reads no other path to it"
            )),
            KeyKind::Shape => misplaced_shape(key, place),
            KeyKind::Addon => misplaced(key, place),
        };
        if let Some(message) = message {
            errors.push(Error::new(entry.span, message));
        }
    }
}

/// Why the shape key `key` does not belong at `place`, or `None` where it does.
fn misplaced_shape(key: &str, place: Place) -> Option<String> {
    let container = matches!(
        place,
        Place::Struct | Place::Enum | Place::Untagged | Place::Tagged
    );
    let variant = matches!(
        place,
        Place::Variant | Place::UntaggedVariant | Place::TaggedVariant
    );
    let message = match key {
        "rename" | "rename_all" if variant => return None,
        "rename" if container => "`rename` names a field or a variant: a type has no JSON name",
        "rename_all" if !container => {
            "`rename_all` names the members of a type or a variant: put it on the type or the \
             variant"
        }
        "alias" | "skip" | "skip_read" | "skip_write" | "skip_write_if" | "omit_empty"
        | "flatten"
            if place != Place::Field =>
        {
            return Some(format!(
                "`{key}` is a field's key: put it on the field it is about"
            ));
        }
        "transparent" | "untagged" | "tag" | "content" | "deny_unknown_fields" if !container => {
            return Some(format!(
                "`{key}` is a struct's or an enum's key: put it on the type it is about"
            ));
        }
        "default" | "via" | "write_with" if variant => {
            return Some(format!(
                "`{key}` is a field's or a type's key: a variant takes none"
            ));
        }
        _ => return None,
    };
    Some(message.to_owned())
}

/// Why the add-on key `key` does not belong at `place`, or `None` where it does.
fn misplaced(key: &str, place: Place) -> Option<String> {
    let field_key = FIELD_KEYS.contains(&key);
    let enum_key = ENUM_KEYS.contains(&key);
    let struct_key = STRUCT_KEYS.contains(&key);
    let message = match place {
        Place::Tagged if key == "after_read" => return None,
        Place::Field | Place::Enum | Place::Untagged | Place::Tagged | Place::Variant
            if struct_key =>
        {
            format!("`{key}` is a struct's key: put it on the struct it is about")
        }
        Place::UntaggedVariant | Place::TaggedVariant if struct_key => {
            format!("a variant takes no `{key}`: it is a struct's key")
        }
        Place::Struct if key == "molang" || key == "molang_with" || key == "wrong_type" => {
            return None;
        }
        Place::Untagged | Place::Tagged if key == "invalid" => return None,
        Place::Tagged if key == "tag_with" => return None,
        _ if key == "tag_with" => {
            "`tag_with` names the variant of a tagged enum with data: put it on one".to_owned()
        }
        Place::Struct | Place::Enum | Place::Untagged | Place::Tagged if field_key => {
            format!("`{key}` is a field's key: put it on the field it is about")
        }
        Place::Enum if key == "unknown" => {
            "`unknown` is about the members of an object: a string enum has none".to_owned()
        }
        Place::Struct if enum_key => {
            format!("`{key}` is a string enum's key: a struct has no names to read")
        }
        Place::Field if enum_key => {
            format!("`{key}` is a string enum's key: put it on the enum")
        }
        Place::Variant if field_key || enum_key || key == "unknown" => {
            format!("a variant of a string enum takes no add-on key, `{key}` included")
        }
        Place::Untagged if enum_key => format!(
            "`{key}` is a string enum's key: an untagged enum with data has no names to \
             read"
        ),
        Place::Untagged | Place::Tagged if key == "unknown" => {
            "`unknown` is about the members of an object: put it on the struct variant \
             whose members it is about"
                .to_owned()
        }
        Place::UntaggedVariant if field_key || enum_key => format!(
            "a variant of an untagged enum takes no `{key}`: put it on the field it is \
             about"
        ),
        Place::Tagged if enum_key => format!(
            "`{key}` is a string enum's key: a tagged enum with data names its variants \
             by `rename`"
        ),
        Place::Enum
        | Place::Untagged
        | Place::Tagged
        | Place::Variant
        | Place::UntaggedVariant
        | Place::TaggedVariant
            if key == "guard" =>
        {
            "`guard` is a rule of a struct's read: put it on the struct or on one of its \
             fields"
                .to_owned()
        }
        // A variant's engines are stored for the code that names it (`tag_with`).
        Place::TaggedVariant if key == "since_engine" || key == "until_engine" => return None,
        Place::TaggedVariant if field_key || enum_key => {
            format!("a variant of a tagged enum takes no `{key}`: put it on the field it is about")
        }
        _ => return None,
    };
    Some(message)
}
