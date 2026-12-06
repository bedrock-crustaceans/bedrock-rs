use bedrock_addon_macros::Components;

struct Toy;
#[derive(bedrock_addon_macros::Json)]
struct Friction(f32);
struct Glint(bool);

fn parse() {}

#[derive(Components)]
#[component(from_only, unknown = Unknown, dynamic = Dynamic)]
enum ToyComponentV1 {
    Friction(Friction),
    Unknown(bedrock_addon_json::Value),
    Dynamic(bedrock_addon_core::document::CustomComponent),
}

fn main() {}
