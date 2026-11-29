use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Boss {
    #[json(fallback = 55)]
    hud_range: i32,
}

fn main() {}
