use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(order = "game")]
#[repr(u8)]
enum Short {
    North,
    South,
    East,
}

impl Short {
    const ALL: [Short; 2] = [Short::North, Short::East];
}

#[derive(Schema)]
#[json(order = "game")]
#[repr(u8)]
enum Twice {
    North,
    South,
}

impl Twice {
    const ALL: &'static [Twice] = &[Twice::North, Twice::North];
}

fn main() {}
