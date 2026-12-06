use bedrock_addon_macros::Components;

struct Toy;
struct Friction(f32);

fn parse() {}
fn written() {}

#[derive(Components)]
#[component(family = Toy, write)]
enum ToyComponent {
    #[component(name = "minecraft:friction", parse = parse)]
    Friction(Friction),
}

#[derive(Components)]
#[component(from_only, write_with = written, triggers)]
enum OldComponent {
    Friction(Friction),
}

fn main() {}
