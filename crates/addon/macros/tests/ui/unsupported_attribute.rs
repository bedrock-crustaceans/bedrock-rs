use bedrock_addon_macros::Components;

struct Toy;
struct Friction(f32);
struct Glint(bool);

fn parse() {}

#[derive(Components)]
#[component(family = Toy)]
enum ToyComponent {
    #[component(name = "minecraft:friction", colour = "red", parse = parse)]
    Friction(Friction),
}

fn main() {}
