use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Read {
    #[schema(read_by = "")]
    none: Option<u8>,
    #[schema(read_by = "sprite text sprite")]
    twice: Option<u8>,
}

fn main() {}
