use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(min = 0, string_only)]
struct Misplaced {
    #[json(string_only)]
    a: Option<i32>,
    #[json(skip, fallback = 1)]
    b: Option<i32>,
}

#[derive(Schema)]
#[json(finite)]
#[repr(u8)]
enum Slot {
    #[json(string_only)]
    Head,
}

fn always(_: &bedrock_addon_core::read::Node<'_>, _: &mut bedrock_addon_core::read::Read<'_>) -> bool {
    true
}

#[derive(Schema)]
#[json(guard = always)]
#[repr(u8)]
enum Side {
    Left,
}

fn main() {}
