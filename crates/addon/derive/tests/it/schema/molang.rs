//! The Molang walk a `Schema` type gets: each `Molang` field under the walk's spec, the spec a
//! field or a struct sets with `molang`, and a walk of its own with `molang_with`.

use bedrock_addon_core::molang::{
    Molang, MolangFieldSpec, MolangVersionSource, MolangVisitor, visit_fields_under,
};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::JsonPath;

use super::walk::core_values;
use super::{Boss, TAGS, boss};

#[test]
fn a_molang_field_is_walked_under_the_spec_of_the_walk() {
    const FAMILY: MolangFieldSpec =
        MolangFieldSpec::DEFAULT.version(MolangVersionSource::FormatVersion);
    let mut value = boss();
    let mut seen = Vec::new();
    visit_fields_under(&mut value, &JsonPath::new(), &FAMILY, |field| {
        seen.push((field.path.to_string(), *field.spec));
    });
    assert_eq!(seen, [("cond".to_owned(), FAMILY)]);
}

fn walk_tags(tags: &mut [Molang], visitor: &mut MolangVisitor<'_>) {
    for (index, tag) in tags.iter_mut().enumerate() {
        visitor.field(index, &TAGS, tag);
    }
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Specs {
    #[schema(molang = TAGS)]
    pub tagged: Option<Molang>,
    #[schema(molang_with = walk_tags)]
    pub tags: Vec<Molang>,
    pub boss: Option<Boss>,
}

#[test]
fn molang_and_molang_with_override_the_default_walk() {
    let mut specs = Specs {
        tagged: Some(Molang::Const(1.0)),
        tags: vec![Molang::Const(2.0)],
        boss: Some(boss()),
    };
    let mut seen = Vec::new();
    visit_fields_under(
        &mut specs,
        &JsonPath::new(),
        &MolangFieldSpec::DEFAULT,
        |field| {
            seen.push((field.path.to_string(), field.spec.admission));
        },
    );
    assert_eq!(
        seen,
        [
            ("tagged".to_owned(), TAGS.admission),
            ("tags/0".to_owned(), TAGS.admission),
            ("boss/cond".to_owned(), MolangFieldSpec::DEFAULT.admission),
        ]
    );
}

/// The walk of [`Walked`]: its own, in place of the walk over its fields.
fn walk_walked(walked: &mut Walked, visitor: &mut MolangVisitor<'_>) {
    if let Some(held) = &mut walked.held {
        visitor.field("held", &TAGS, held);
    }
}

/// A struct whose Molang walk is its own (`molang_with` on the struct).
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = walk_walked)]
pub struct Walked {
    pub tagged: Option<Molang>,
    pub held: Option<Molang>,
}

#[test]
fn a_struct_s_own_molang_walk_replaces_the_walk_over_its_fields() {
    let mut walked = Walked {
        tagged: Some(Molang::Const(1.0)),
        held: Some(Molang::Const(2.0)),
    };
    let mut seen = Vec::new();
    visit_fields_under(
        &mut walked,
        &JsonPath::new(),
        &MolangFieldSpec::DEFAULT,
        |field| {
            seen.push((field.path.to_string(), field.spec.admission));
        },
    );
    assert_eq!(seen, [("held".to_owned(), TAGS.admission)]);
}

#[test]
fn item_descriptor_tags_and_named_conditions_are_molang_fields_under_the_default_spec() {
    const FAMILY: MolangFieldSpec =
        MolangFieldSpec::DEFAULT.version(MolangVersionSource::FormatVersion);
    let mut values = core_values();
    let mut seen = Vec::new();
    visit_fields_under(&mut values, &JsonPath::new(), &FAMILY, |field| {
        seen.push((field.path.to_string(), *field.spec));
    });
    let paths: Vec<&str> = seen.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "item/tags",
            "items/1/tags",
            "render_controllers/1/controller.render.saddle",
            "animate/1/look",
        ]
    );
    assert!(seen.iter().all(|(_, spec)| *spec == FAMILY), "{seen:?}");
}

/// `molang` on fields whose types walk Molang of their own: the spec is the nested
/// walk's default, for every field below that has none of its own.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct NestedSpecs {
    #[schema(molang = TAGS)]
    pub item: Option<bedrock_addon_shared_shapes::ItemDescriptor>,
    #[schema(molang = TAGS)]
    pub tagged_boss: Option<Boss>,
    pub boss: Option<Boss>,
}

#[test]
fn molang_on_a_nested_walk_sets_that_walks_default_spec() {
    let mut nested: NestedSpecs = bedrock_addon_core::schema::read_value(
        &bedrock_addon_json::from_str_jsonc(r#"{"item": {"tags": "q.any_tag('a')"}}"#)
            .expect("the document is JSON"),
    )
    .expect("the document reads");
    nested.tagged_boss = Some(boss());
    nested.boss = Some(boss());
    let mut seen = Vec::new();
    visit_fields_under(
        &mut nested,
        &JsonPath::new(),
        &MolangFieldSpec::DEFAULT,
        |field| {
            seen.push((field.path.to_string(), *field.spec));
        },
    );
    assert_eq!(
        seen,
        [
            ("item/tags".to_owned(), TAGS),
            ("tagged_boss/cond".to_owned(), TAGS),
            ("boss/cond".to_owned(), MolangFieldSpec::DEFAULT),
        ]
    );
}

/// `molang` on a struct: the default spec of the walk below it, for the fields of its
/// own and of the structs it holds, unless one of them states another.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang = TAGS)]
pub struct RootSpec {
    pub item: Option<bedrock_addon_shared_shapes::ItemDescriptor>,
    pub boss: Option<Boss>,
    pub plain: Option<Molang>,
    #[schema(molang = MolangFieldSpec::KEPT)]
    pub kept: Option<Molang>,
}

#[test]
fn molang_on_a_struct_is_the_default_spec_of_the_walk_below_it() {
    let mut root: RootSpec = bedrock_addon_core::schema::read_value(
        &bedrock_addon_json::from_str_jsonc(r#"{"item": {"tags": "q.any_tag('a')"}}"#)
            .expect("the document is JSON"),
    )
    .expect("the document reads");
    root.boss = Some(boss());
    root.plain = Some(Molang::Const(1.0));
    root.kept = Some(Molang::Const(2.0));
    let mut seen = Vec::new();
    visit_fields_under(
        &mut root,
        &JsonPath::new(),
        &MolangFieldSpec::DEFAULT,
        |field| {
            seen.push((field.path.to_string(), *field.spec));
        },
    );
    assert_eq!(
        seen,
        [
            ("item/tags".to_owned(), TAGS),
            ("boss/cond".to_owned(), TAGS),
            ("plain".to_owned(), TAGS),
            ("kept".to_owned(), MolangFieldSpec::KEPT),
        ]
    );
}
