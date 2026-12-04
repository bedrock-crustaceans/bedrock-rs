use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Shapes {
    #[schema(iterated)]
    one: Option<u8>,
    #[schema(or_kept = "told")]
    plain: u8,
    #[schema(reads_null)]
    never_null: u8,
    #[schema(drop)]
    not_a_list: Option<u8>,
    #[schema(if_kind)]
    always_read: u8,
}

fn main() {}
