use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(quiet = 5)]
struct NotNames {
    a: Option<i32>,
}

#[derive(Schema)]
struct OnAField {
    #[json(after_read = nothing, quiet = "a")]
    a: Option<i32>,
}

#[derive(Schema)]
#[json(after_read = nothing, after_read = nothing)]
struct Twice {
    a: Option<i32>,
}

fn main() {}
