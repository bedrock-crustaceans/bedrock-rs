//! The animation file of an emote piece read by the animation family, with and without the
//! Molang compile check.

use bedrock_addon::families::persona::PersonaPieces;

use crate::persona::common::{PIECE_PACK, hat, only};

/// An emote piece with `sources` as its `animation_sources` and `files` beside it.
fn emote(sources: &str, files: &[(&str, &str)]) -> PersonaPieces {
    hat(
        &format!(
            r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "animation_sources": {sources} }}"#
        ),
        files,
    )
}

const WAVE: &str = r#"[{ "name": "animation.wave", "animationFile": "wave.animation.json" }]"#;

#[cfg(feature = "animation")]
#[test]
fn the_emote_file_is_a_client_animation_file_with_the_bone_hip_as_waist() {
    use bedrock_addon::document::Content;
    use bedrock_addon::families::animation::AnimationFile;
    use bedrock_addon::load::LoadContext;

    let pieces = emote(
        WAVE,
        &[(
            "wave.animation.json",
            r#"{ "format_version": "1.8.0", "animations": { "animation.wave": { "loop": true, "bones": { "hip": { "rotation": [0, 10, 0] } } } } }"#,
        )],
    );
    let emote = only(&pieces).emote.as_ref().unwrap();
    let text = bedrock_addon::json::to_text(&emote.json).unwrap();
    let cx = emote.context(&LoadContext::detached());
    let document = AnimationFile::parse(&emote.path, text.as_bytes(), &cx)
        .unwrap_or_else(|rejected| panic!("{rejected:?}"));
    assert!(!document.diagnostics().has_errors());
    let animation = document
        .value()
        .animations
        .get(&format!("animation.wave.{PIECE_PACK}"))
        .expect("the renamed animation");
    let bones: Vec<&str> = animation
        .bones
        .iter()
        .flatten()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(bones, ["waist"]);
}

/// The Molang of an emote, compiled as the game compiles it.
#[cfg(feature = "molang")]
mod molang {
    use bedrock_addon::families::persona::PersonaPiece;
    use bedrock_addon::pack::PackType;

    use super::WAVE;
    use crate::persona::common::{PIECE_PACK, lines, manifest, only, open};

    const META: &str = "pieces/hat/hat.meta.json";

    /// The emote file of a piece pack whose manifest says 1.21.0, and the context of that pack as
    /// an ordinary resource pack's files are read in.
    fn emote_of_a_pack_of_1_21_0() -> (
        bedrock_addon::families::persona::EmoteAnimation,
        String,
        bedrock_addon::load::LoadContext,
    ) {
        use bedrock_addon::load::LoadContext;
        use bedrock_addon::molang::RawVersion;
        use bedrock_addon::version::MinEngineVersion;

        let animation = r#"{ "format_version": "1.8.0", "animations": { "animation.wave": { "blend_weight": "query.is_on_screen ? 1 : 0", "anim_time_update": "query.distance_from_camera", "start_delay": "'a' + 1", "bones": { "head": { "rotation": ["math.sin(query.anim_time * 180) * 10", 0, 0] } } } } }"#;
        // The piece pack's manifest says 1.21.0.
        let pack = open(
            &manifest(PIECE_PACK, "persona_piece", Some("[1, 21, 0]")),
            &[
                (
                    META,
                    &format!(
                        r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "animation_sources": {WAVE} }}"#
                    ),
                ),
                ("pieces/hat/wave.animation.json", animation),
                ("texts/en_US.lang", "persona.hat.title=Hat\n"),
            ],
        );
        let pieces = PersonaPiece::load_all(&pack);
        assert_eq!(lines(&pieces), Vec::<String>::new());
        let emote = only(&pieces).emote.clone().unwrap();
        let text = bedrock_addon::json::to_text(&emote.json).unwrap();

        // The pack's own context: Molang version 13 of 1.21.0.
        let mut of_pack = LoadContext::detached();
        of_pack.pack_type = PackType::Resource;
        let v1_21 = MinEngineVersion::new(1, 21, 0);
        of_pack.molang_version = RawVersion::from(v1_21.molang_version());
        of_pack.min_engine_version = Some(v1_21);
        of_pack.molang = Some(std::sync::Arc::new(
            bedrock_addon::molang::MolangCheck::default(),
        ));
        (emote, text, of_pack)
    }

    #[test]
    fn an_emotes_molang_is_of_version_0() {
        use bedrock_addon::families::persona::EMOTE_MOLANG_VERSION;
        use bedrock_addon::molang::{MolangVersion, RawVersion};
        use bedrock_addon::version::MinEngineVersion;

        assert_eq!(EMOTE_MOLANG_VERSION, MolangVersion::V0);
        let (emote, _, of_pack) = emote_of_a_pack_of_1_21_0();
        let cx = emote.context(&of_pack);
        assert_eq!(cx.molang_version, RawVersion::from(MolangVersion::V0));
        assert_eq!(cx.min_engine_version, Some(MinEngineVersion::new(1, 14, 0)));
    }

    #[test]
    fn an_emote_is_a_client_animation_whatever_the_type_of_the_pack_the_piece_is_in() {
        let (emote, _, of_pack) = emote_of_a_pack_of_1_21_0();
        let mut of_piece_pack = of_pack.clone();
        of_piece_pack.pack_type = PackType::PersonaPiece;
        assert_eq!(emote.context(&of_piece_pack).pack_type, PackType::Resource);
    }

    #[test]
    fn an_emote_file_read_as_an_emote_has_no_molang_finding() {
        use bedrock_addon::document::Content;
        use bedrock_addon::families::animation::AnimationFile;

        let (emote, text, of_pack) = emote_of_a_pack_of_1_21_0();
        let cx = emote.context(&of_pack);
        let as_emote = AnimationFile::parse(&emote.path, text.as_bytes(), &cx)
            .unwrap_or_else(|rejected| panic!("{rejected:?}"));
        assert_eq!(
            as_emote
                .diagnostics()
                .iter()
                .map(crate::persona::common::line)
                .collect::<Vec<_>>(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_same_file_read_as_an_ordinary_client_animation_is_refused_for_its_molang() {
        use bedrock_addon::document::Content;
        use bedrock_addon::families::animation::AnimationFile;

        let (emote, text, of_pack) = emote_of_a_pack_of_1_21_0();
        let ordinary = AnimationFile::parse(&emote.path, text.as_bytes(), &of_pack);
        let findings: Vec<String> = match &ordinary {
            Ok(document) => document
                .diagnostics()
                .iter()
                .map(crate::persona::common::line)
                .collect(),
            Err(rejected) => rejected
                .diagnostics
                .iter()
                .map(crate::persona::common::line)
                .collect(),
        };
        assert_eq!(
            findings,
            [
                "error core/invalid_molang pieces/hat/wave.animation.json animations/animation.wave.00000000-0000-4000-8000-000000000051/start_delay"
            ]
        );
    }
}
