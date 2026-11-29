use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Wrong {
    #[json(foreign_event)]
    event: Option<String>,
}

fn main() {}
