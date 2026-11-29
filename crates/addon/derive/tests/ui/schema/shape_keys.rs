use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Shapes {
    #[json(iterated)]
    one: Option<u8>,
    #[json(or_kept = "told")]
    plain: u8,
    #[json(reads_null)]
    never_null: u8,
    #[json(drop)]
    not_a_list: Option<u8>,
    #[json(if_kind)]
    always_read: u8,
}

fn main() {}
