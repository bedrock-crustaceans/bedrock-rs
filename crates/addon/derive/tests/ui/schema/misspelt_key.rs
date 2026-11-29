use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Typo {
    #[json(fallbak = 1)]
    a: Option<i32>,
}

fn main() {}
