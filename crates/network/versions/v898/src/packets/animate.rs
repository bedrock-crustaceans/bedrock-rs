use bedrock_network_version_traits::ProtoVersion;
use bedrock_network_macros::{ProtoCodec, packet};
use bedrock_network_core::ProtoCodec;
use bedrock_network_core::error::ProtoCodecError;
use std::io::{Read, Write};

#[packet(id = 44)]
#[derive(ProtoCodec, Clone, Debug)]
pub struct AnimatePacket<V: ProtoVersion> {
    pub action: AnimatePacketAction,
    pub target_runtime_id: V::ActorRuntimeID,
    #[endianness(le)]
    pub data: f32,
    pub swing_source: Option<SwingSource>,
}

#[derive(ProtoCodec, Clone, Debug)]
#[enum_repr(i8)]
#[repr(i8)]
pub enum AnimatePacketAction {
    NoAction = 0,
    Swing = 1,
    WakeUp = 3,
    CriticalHit = 4,
    MagicCriticalHit = 5,
}

#[derive(Clone, Debug)]
pub enum SwingSource {
    None,
    Build,
    Mine,
    Interact,
    Attack,
    UseItem,
    ThrowItem,
    DropItem,
    Event,
}

impl TryFrom<String> for SwingSource {
    type Error = ProtoCodecError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_ref() {
            "none" => Ok(SwingSource::None),
            "build" => Ok(SwingSource::Build),
            "mine" => Ok(SwingSource::Mine),
            "interact" => Ok(SwingSource::Interact),
            "attack" => Ok(SwingSource::Attack),
            "useitem" => Ok(SwingSource::UseItem),
            "throwitem" => Ok(SwingSource::ThrowItem),
            "dropitem" => Ok(SwingSource::DropItem),
            "event" => Ok(SwingSource::Event),
            invalid => Err(ProtoCodecError::InvalidEnumID(
                invalid.to_string(),
                "SwingSource",
            )),
        }
    }
}

impl From<SwingSource> for String {
    fn from(source: SwingSource) -> Self {
        match source {
            SwingSource::None => "none",
            SwingSource::Build => "build",
            SwingSource::Mine => "mine",
            SwingSource::Interact => "interact",
            SwingSource::Attack => "attack",
            SwingSource::UseItem => "useitem",
            SwingSource::ThrowItem => "throwitem",
            SwingSource::DropItem => "dropitem",
            SwingSource::Event => "event",
        }
        .to_string()
    }
}

impl ProtoCodec for SwingSource {
    fn serialize<W: Write>(&self, stream: &mut W) -> Result<(), ProtoCodecError> {
        String::serialize(&String::from(self.clone()), stream)
    }

    fn deserialize<R: Read>(stream: &mut R) -> Result<Self, ProtoCodecError> {
        Self::try_from(String::deserialize(stream)?)
    }

    fn size_hint(&self) -> usize {
        String::from(self.clone()).size_hint()
    }
}
