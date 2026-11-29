use bedrock_addon_core::schema::Schema;

/// A type with a check, a Molang walk and a writer, and no read.
#[derive(bedrock_addon_derive::Json)]
struct Unread {
    v: u8,
}

bedrock_addon_core::impl_schema_leaf!(Unread);
bedrock_addon_core::impl_no_molang!(Unread);

#[derive(Schema)]
struct Holder {
    inner: Option<Unread>,
    plain: Unread,
}

fn main() {}
