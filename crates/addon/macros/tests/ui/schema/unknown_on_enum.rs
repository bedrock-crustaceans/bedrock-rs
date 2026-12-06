use bedrock_addon_core::schema::Schema;

// A string enum has no members, so no unknown ones.
#[derive(Schema)]
#[schema(unknown = "keep")]
#[repr(u8)]
enum Slot {
    Head,
}

fn main() {}
