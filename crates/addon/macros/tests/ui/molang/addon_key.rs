use bedrock_addon_core::molang::{Molang, MolangFields};

// `MolangFields` reads the JSON shape's keys: a spec or a hand walk is `Schema`'s.
#[derive(MolangFields)]
struct Spec {
    #[schema(molang = bedrock_addon_core::molang::MolangFieldSpec::DEFAULT)]
    value: Molang,
}

fn main() {}
