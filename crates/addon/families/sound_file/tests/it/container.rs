//! The container an audio file is told to be from its first bytes, and which extensions each
//! container fits.

use bedrock_addon_family_sound_file::{AudioContainer, AudioExt};

/// An FSB5 header with `subsounds` sounds in FADPCM.
fn fsb(subsounds: u32) -> Vec<u8> {
    let mut head = b"FSB5".to_vec();
    for word in [1u32, subsounds, 0, 0, 0, 16] {
        head.extend(word.to_le_bytes());
    }
    head.resize(64, 0);
    head
}

/// The first page of an Ogg stream whose first packet starts with `packet`.
fn ogg(packet: &[u8]) -> Vec<u8> {
    let mut head = b"OggS".to_vec();
    head.resize(28, 0);
    head.extend(packet);
    head.resize(64, 0);
    head
}

/// The head of an Ogg Vorbis file.
fn vorbis() -> Vec<u8> {
    ogg(b"\x01vorbis")
}

/// The head of a RIFF WAVE file.
fn wav() -> Vec<u8> {
    let mut head = b"RIFF\x24\x00\x00\x00WAVEfmt ".to_vec();
    head.resize(64, 0);
    head
}

/// Each of the first bytes of a file the client meets, and the container they name.
#[test]
fn the_container_is_told_from_the_first_bytes() {
    let cases: Vec<(Vec<u8>, AudioContainer)> = vec![
        (b"ID3\x04\x00".to_vec(), AudioContainer::Mpeg),
        (vec![0xFF, 0xFB, 0x90, 0x00], AudioContainer::Mpeg),
        (vec![0xFF, 0x1B], AudioContainer::Unknown),
        (ogg(b"OpusHead"), AudioContainer::OggOther),
        (vorbis(), AudioContainer::OggVorbis),
        (Vec::new(), AudioContainer::Empty),
        (b"hello".to_vec(), AudioContainer::Unknown),
        (wav(), AudioContainer::RiffWave),
        (
            b"RIFF\x00\x00\x00\x00AVI ".to_vec(),
            AudioContainer::Unknown,
        ),
        (
            fsb(1),
            AudioContainer::Fsb5 {
                version: 1,
                subsounds: 1,
                codec: 16,
            },
        ),
        (
            fsb(2),
            AudioContainer::Fsb5 {
                version: 1,
                subsounds: 2,
                codec: 16,
            },
        ),
    ];
    for (bytes, container) in &cases {
        assert_eq!(AudioContainer::sniff(bytes), *container, "{bytes:?}");
    }
}

/// Each extension takes its own container and no other.
#[test]
fn an_extension_fits_only_its_own_container() {
    let (bank, vorbis, wave) = (
        AudioContainer::sniff(&fsb(1)),
        AudioContainer::OggVorbis,
        AudioContainer::RiffWave,
    );
    for (ext, fitting) in [
        (AudioExt::Fsb, bank),
        (AudioExt::Ogg, vorbis),
        (AudioExt::Wav, wave),
    ] {
        for container in [
            bank,
            vorbis,
            wave,
            AudioContainer::Mpeg,
            AudioContainer::OggOther,
            AudioContainer::Empty,
            AudioContainer::Unknown,
        ] {
            assert_eq!(
                container.fits(ext),
                container == fitting,
                "{ext:?} {container:?}"
            );
        }
    }
}

#[test]
fn the_probe_order_is_fsb_then_ogg_then_wav() {
    assert_eq!(
        AudioExt::PROBE_ORDER,
        [AudioExt::Fsb, AudioExt::Ogg, AudioExt::Wav]
    );
}
