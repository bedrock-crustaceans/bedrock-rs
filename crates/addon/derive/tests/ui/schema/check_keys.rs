use bedrock_addon_core::schema::{Schema, SchemaCx};

fn rule(_: &mut Rules, _: &mut SchemaCx<'_>) {}

#[derive(Schema)]
#[json(min_len = 1)]
struct Misplaced {
    a: Option<Vec<u8>>,
}

#[derive(Schema)]
struct Rules {
    #[json(rule = rule)]
    a: Option<u8>,
    #[json(min_len = "one")]
    b: Option<Vec<u8>>,
    #[json(max_len = 1, max_len = 2)]
    c: Option<Vec<u8>>,
}

#[derive(Schema)]
#[json(rule = rule, rule = rule)]
#[repr(u8)]
enum Slot {
    Head,
}

fn main() {}
