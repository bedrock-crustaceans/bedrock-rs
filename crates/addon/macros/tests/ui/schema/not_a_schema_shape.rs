use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[repr(u8)]
enum Shape {
    Unit,
    Data(i32, i32),
}

#[derive(Schema)]
struct Fixed<const N: usize> {
    value: [u8; N],
}

#[derive(Schema)]
struct Generic<T> {
    value: T,
}

fn main() {}
