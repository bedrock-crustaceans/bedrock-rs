use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[schema(min = 0, string_only)]
struct Misplaced {
    #[schema(string_only)]
    a: Option<i32>,
    #[schema(skip, fallback = 1)]
    b: Option<i32>,
}

#[derive(Schema)]
#[schema(finite)]
#[repr(u8)]
enum Slot {
    #[schema(string_only)]
    Head,
}

fn always(_: &bedrock_addon_core::read::Node<'_>, _: &mut bedrock_addon_core::read::Read<'_>) -> bool {
    true
}

#[derive(Schema)]
#[schema(guard = always)]
#[repr(u8)]
enum Side {
    Left,
}

fn main() {}
