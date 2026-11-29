//! A JSON Schema of a described type: [`json_schema`].

use std::any::TypeId;

use super::{Constraints, Descriptor, Field, Form, Kind, Presence, Repr, Scalar, Special, Variant};
use crate::{Object, Value, from_str, json};

/// The JSON Schema (draft 2020-12) of the documents of the type `descriptor` describes.
///
/// A struct or an enum is a definition in `$defs`, named by its Rust path (with its generic
/// arguments), that every use refers to by `$ref`, so a type that holds itself is finite. A
/// field's constraints are the keywords of its value (`min` is `minimum`, `min_len` is
/// `minLength`, `minItems` or `minProperties` by the value), its literal `default` is `default`,
/// and what a document may leave out is not `required`. Fields the JSON never carries and the
/// unknown members a struct keeps are left out; a Molang value is a number, a boolean, a
/// string or the object form, and an untyped value or a leaf the descriptor does not describe is any value.
#[must_use]
pub fn json_schema(descriptor: &'static Descriptor) -> Value {
    let mut cx = Cx::default();
    let mut schema = Object::new();
    schema.insert("$schema", "https://json-schema.org/draft/2020-12/schema");
    schema.extend(cx.schema(descriptor, &Constraints::NONE));
    if !cx.defs.is_empty() {
        schema.insert("$defs", cx.defs);
    }
    Value::Object(schema)
}

/// The name of `d` with its generic arguments, each by its own full name.
fn full_name(d: &'static Descriptor) -> String {
    if d.args.is_empty() {
        return d.name.to_owned();
    }
    let args: Vec<_> = d.args.iter().map(|arg| full_name(arg())).collect();
    format!("{}<{}>", d.name, args.join(", "))
}

/// The descriptor whose kind a value of `d` has: the one field of a transparent struct, itself
/// resolved the same way.
fn through_transparent(d: &'static Descriptor) -> &'static Descriptor {
    match d.kind {
        Kind::Struct(item) if d.special.is_none() && item.transparent && item.fields.len() == 1 => {
            through_transparent(item.fields[0].descriptor())
        }
        _ => d,
    }
}

/// The definitions made so far, and the types whose definition is begun with the names they
/// were given.
#[derive(Default)]
struct Cx {
    defs: Object,
    begun: Vec<(TypeId, String)>,
}

impl Cx {
    /// The schema of values of `d` held to `held` beside its own constraints.
    fn schema(&mut self, d: &'static Descriptor, held: &Constraints) -> Object {
        let mut out = match (d.special, d.kind) {
            (Some(special), _) => special_schema(special),
            (None, Kind::Option(inner)) => {
                let some = self.schema(inner(), held);
                return object(json!({"anyOf": [some, {"type": "null"}]}));
            }
            (None, Kind::Pointer(inner)) => return self.schema(inner(), held),
            (None, Kind::Struct(item)) if item.transparent && item.fields.len() == 1 => {
                let field = &item.fields[0];
                self.schema(field.descriptor(), &field.constraints)
            }
            (None, Kind::Struct(_) | Kind::Enum(_)) => self.definition(d),
            (None, Kind::List(item)) => items("array", self.schema(item(), &Constraints::NONE)),
            (None, Kind::Set(item)) => {
                let mut set = items("array", self.schema(item(), &Constraints::NONE));
                set.insert("uniqueItems", true);
                set
            }
            (None, Kind::Map { value, .. }) => {
                let value = self.schema(value(), &Constraints::NONE);
                object(json!({"type": "object", "additionalProperties": value}))
            }
            (None, Kind::Array { element, len }) => {
                let mut array = items("array", self.schema(element(), &Constraints::NONE));
                array.insert("minItems", len);
                array.insert("maxItems", len);
                array
            }
            (None, Kind::Tuple(links)) => {
                let all = links
                    .iter()
                    .map(|link| self.schema(link(), &Constraints::NONE));
                prefix_items(all.map(Value::Object).collect())
            }
            (None, Kind::Scalar(scalar)) => object(json!({"type": scalar_type(scalar)})),
            (None, Kind::Value | Kind::Opaque) => Object::new(),
        };
        let shape = through_transparent(d).kind;
        let text = matches!(shape, Kind::Scalar(Scalar::String | Scalar::Char));
        let lengths = match shape {
            Kind::Map { .. } => "Properties",
            _ if text => "Length",
            _ => "Items",
        };
        for constraints in [&d.constraints, held] {
            let numbers = [
                ("minimum", constraints.min),
                ("maximum", constraints.max),
                ("exclusiveMinimum", constraints.above),
                ("exclusiveMaximum", constraints.below),
                ("multipleOf", constraints.multiple_of),
            ];
            for (key, number) in numbers {
                out.put_opt(key, number.map(whole_or_real));
            }
            out.put_opt(format!("min{lengths}"), constraints.min_len);
            out.put_opt(format!("max{lengths}"), constraints.max_len);
            if text && !constraints.names.is_empty() {
                out.insert("enum", constraints.names.to_vec());
            }
        }
        out
    }

    /// A reference to the definition of the struct or enum `d`, made on first use.
    fn definition(&mut self, d: &'static Descriptor) -> Object {
        let id = (d.type_id)();
        let known = self.begun.iter().find(|(begun, _)| *begun == id);
        let name = if let Some((_, name)) = known {
            name.clone()
        } else {
            let name = self.free_name(&full_name(d));
            self.begun.push((id, name.clone()));
            // Holds the place while the body is made, so the entries stay in order of use.
            self.defs.insert(name.as_str(), Value::Null);
            let body = match d.kind {
                Kind::Struct(item) => self.members(item.form, item.fields),
                Kind::Enum(item) => self.variants(item.repr, item.variants),
                _ => Object::new(),
            };
            self.defs.insert(name.as_str(), body);
            name
        };
        object(json!({"$ref": format!("#/$defs/{name}")}))
    }

    /// `wanted`, or `wanted` with a number after it when another type has taken the name.
    fn free_name(&self, wanted: &str) -> String {
        let taken = |name: &str| self.begun.iter().any(|(_, begun)| begun == name);
        let mut name = wanted.to_owned();
        let mut n = 2;
        while taken(&name) {
            name = format!("{wanted}#{n}");
            n += 1;
        }
        name
    }

    /// The schema of the members `fields` of a struct or a variant, in the form `form`.
    fn members(&mut self, form: Form, fields: &'static [Field]) -> Object {
        let (mut properties, mut required, mut flattened) = (Object::new(), Vec::new(), Vec::new());
        let carried = fields
            .iter()
            .filter(|field| !(field.skip_read && field.skip_write));
        let carried: Vec<_> = carried.filter(|f| !is_unknown_members(f)).collect();
        if form == Form::Tuple {
            let all = carried.iter().map(|field| self.field(field));
            return prefix_items(all.map(Value::Object).collect());
        }
        for field in carried {
            if field.flatten {
                flattened.push(Value::Object(
                    self.schema(field.descriptor(), &field.constraints),
                ));
                continue;
            }
            properties.insert(field.name, self.field(field));
            if field.presence == Presence::Required && !field.skip_read {
                required.push(field.name);
            }
        }
        let mut object = object(json!({"type": "object", "properties": properties}));
        object.put_unless_empty("required", required);
        object.put_unless_empty("allOf", flattened);
        object
    }

    /// The schema of one field's value, with its default.
    fn field(&mut self, field: &'static Field) -> Object {
        let mut schema = self.schema(field.descriptor(), &field.constraints);
        // A default is JSON text the derive checked to be a literal.
        let default = field.default.and_then(|text| from_str(text).ok());
        schema.put_opt("default", default);
        schema
    }

    /// The schema of an enum: one of its variants, as `repr` tells it.
    fn variants(&mut self, repr: Repr, variants: &'static [Variant]) -> Object {
        if repr == Repr::External && variants.iter().all(|variant| variant.form == Form::Unit) {
            let names: Vec<_> = variants.iter().map(|variant| variant.name).collect();
            return object(json!({"enum": names}));
        }
        let mut arms = Vec::new();
        for variant in variants {
            let body = (variant.form != Form::Unit).then(|| match variant.form {
                Form::Tuple if variant.fields.len() == 1 => self.schema(
                    variant.fields[0].descriptor(),
                    &variant.fields[0].constraints,
                ),
                form => self.members(form, variant.fields),
            });
            let name = variant.name;
            arms.push(match (repr, body) {
                (Repr::External, None) => json!({"const": name}),
                (Repr::External, Some(body)) => json!({
                    "type": "object",
                    "properties": {(name): body},
                    "required": [name],
                    "additionalProperties": false,
                }),
                (Repr::Internal { tag }, body) => {
                    let tagged = json!({
                        "type": "object", "properties": {(tag): {"const": name}}, "required": [tag]
                    });
                    match body {
                        None => tagged,
                        Some(body) => json!({"allOf": [tagged, body]}),
                    }
                }
                (Repr::Adjacent { tag, content }, body) => {
                    let mut tagged = object(json!({
                        "type": "object", "properties": {(tag): {"const": name}}, "required": [tag]
                    }));
                    if let Some(body) = body {
                        tagged.insert(
                            "properties",
                            json!({(tag): {"const": name}, (content): body}),
                        );
                    }
                    Value::Object(tagged)
                }
                (Repr::Untagged, body) => {
                    body.map_or_else(|| json!({"type": "null"}), Value::Object)
                }
            });
        }
        let key = if repr == Repr::Untagged {
            "anyOf"
        } else {
            "oneOf"
        };
        object(json!({(key): arms}))
    }
}

/// Whether `field` holds the unknown members of its struct, which no schema names.
fn is_unknown_members(field: &Field) -> bool {
    matches!(
        field.descriptor().special,
        Some(Special::Extra | Special::UnknownMembers)
    )
}

/// `value`, which `json!` made an object.
fn object(value: Value) -> Object {
    match value {
        Value::Object(object) => object,
        _ => Object::new(),
    }
}

/// An array schema of `item`.
fn items(kind: &str, item: Object) -> Object {
    object(json!({"type": kind, "items": item}))
}

/// A fixed-length array schema of `prefix` as its elements, each its own.
fn prefix_items(prefix: Vec<Value>) -> Object {
    let len = prefix.len();
    object(json!({"type": "array", "prefixItems": prefix, "minItems": len, "maxItems": len}))
}

/// A bound as the integer it is where it is whole, else as a real.
fn whole_or_real(number: f64) -> Value {
    let whole = number.fract() == 0.0 && number.abs() < 9e15;
    // Checked whole and within `i64`.
    #[allow(clippy::cast_possible_truncation, reason = "a whole number below 9e15")]
    if whole {
        Value::from(number as i64)
    } else {
        Value::from(number)
    }
}

/// The JSON Schema type of a scalar.
fn scalar_type(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Unit => "null",
        Scalar::Bool => "boolean",
        Scalar::Char | Scalar::String => "string",
        Scalar::F32 | Scalar::F64 => "number",
        _ => "integer",
    }
}

/// The object form of a Molang expression, `{"expression", "version"}`.
fn molang_object() -> Value {
    json!({
        "type": "object",
        "properties": {"expression": {"type": "string"}, "version": {"type": "integer"}},
        "required": ["expression"],
    })
}

/// The schema of a leaf a walk treats apart.
fn special_schema(special: Special) -> Object {
    match special {
        Special::Molang => object(json!({"anyOf": [
            {"type": ["number", "boolean", "string"]}, molang_object()
        ]})),
        Special::MolangSource => object(json!({"anyOf": [{"type": "string"}, molang_object()]})),
        Special::MolangList => object(json!({"anyOf": [
            {"type": ["number", "boolean", "string", "array"]}, molang_object()
        ]})),
        _ => Object::new(),
    }
}
