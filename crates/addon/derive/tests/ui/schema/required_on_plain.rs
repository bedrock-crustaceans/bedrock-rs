use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Boss {
    #[schema(required)]
    hud_range: i32,
}

fn main() {}
