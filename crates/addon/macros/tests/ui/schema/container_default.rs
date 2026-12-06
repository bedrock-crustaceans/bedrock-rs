use bedrock_addon_core::schema::Schema;

// A container `default` fills a missing member from the field type's `Default`, not from the
// field's own `default = ..`: a `Schema` struct states each field's instead.
#[derive(Schema)]
#[schema(default)]
struct Filled {
    #[schema(default = 2.0)]
    radius: f32,
    count: i32,
}

fn main() {}
