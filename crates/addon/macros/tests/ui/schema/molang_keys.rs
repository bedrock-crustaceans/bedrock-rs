use bedrock_addon_core::molang::{Molang, MolangFieldSpec, MolangVisitor};
use bedrock_addon_core::schema::Schema;

const SPEC: MolangFieldSpec = MolangFieldSpec::DEFAULT;

fn walk(_: &mut Option<Molang>, _: &mut MolangVisitor<'_>) {}

#[derive(Schema)]
struct Specs {
    #[schema(molang = SPEC, molang_with = walk)]
    both: Option<Molang>,
    #[schema(molang = SPEC)]
    not_molang: Option<String>,
}

fn main() {}
