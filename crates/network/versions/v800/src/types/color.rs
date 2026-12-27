use bedrock_network_core::error::ProtoCodecError;
use bedrock_network_core::{ProtoCodec, ProtoCodecLE};
use std::io::{Read, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl ProtoCodec for Color {
    fn serialize<W: Write>(&self, stream: &mut W) -> Result<(), ProtoCodecError> {
        let argb = u32::from_le_bytes([self.b, self.g, self.r, self.a]);
        <u32 as ProtoCodecLE>::serialize(&argb, stream)?;
        Ok(())
    }

    fn deserialize<R: Read>(stream: &mut R) -> Result<Self, ProtoCodecError> {
        let [b, g, r, a] = <u32 as ProtoCodecLE>::deserialize(stream)?.to_le_bytes();
        Ok(Color { r, g, b, a })
    }

    fn size_hint(&self) -> usize {
        size_of::<u32>()
    }
}
