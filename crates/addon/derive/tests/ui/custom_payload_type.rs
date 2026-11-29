use bedrock_addon_derive::Components;

struct Toy;
#[derive(bedrock_addon_derive::Json)]
struct Friction(f32);
struct Glint(bool);

fn parse() {}

#[derive(Components)]
#[component(from_only, custom = Custom, unknown = Unknown)]
enum ToyComponentV1 {
    Friction(Friction),
    Custom(String),
    Unknown(bedrock_addon_json::Value),
}

fn main() {}
