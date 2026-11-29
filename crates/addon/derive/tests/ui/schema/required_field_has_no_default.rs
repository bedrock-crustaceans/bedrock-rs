use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Boss {
    #[json(default = 55)]
    hud_range: i32,
    color: u32,
}

fn main() {
    let _ = Boss::default();
}
