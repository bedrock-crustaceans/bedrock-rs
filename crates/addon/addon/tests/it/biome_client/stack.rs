//! The registry of `rp.biomes_client()`: the walk of `biomes/`, the claim of an identifier by
//! the highest pack, documents of one identifier in one pack, beta documents and the default
//! path.

use bedrock_addon::diagnostic::codes;
use bedrock_addon::diagnostic::{Code, Diagnostic, Severity};
use bedrock_addon::document::{Content, Placed};
use bedrock_addon::families::biome_client::component::SkyColor;
use bedrock_addon::families::biome_client::{BiomeClient, Color255Rgb};
use bedrock_addon::id::BiomeId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, Pack, PackOrigin, PackSide, PackStack, Resource};

use super::common::{biome, document, manifest, pack};

/// A client biome named `identifier` whose sky colour tells the packs apart.
pub(super) fn sky(identifier: &str, color: &str) -> String {
    biome(
        "1.21.130",
        identifier,
        &format!(r#""minecraft:sky_color": {{"sky_color": "{color}"}}"#),
    )
}

/// The resource stack of `packs`, top first.
fn stack(packs: Vec<Pack>) -> PackStack<Resource> {
    PackStack::<Resource>::of(packs, LoadOptions::default()).expect("a stack")
}

/// The sky colour of the effective `identifier`.
fn sky_of(stack: &PackStack<Resource>, identifier: &str) -> Option<String> {
    let biomes = stack.biomes_client();
    let biome = biomes.get(&BiomeId::parse(identifier))?;
    match &biome.components.get::<SkyColor>()?.sky_color {
        Color255Rgb::Hex(text) => Some(text.clone()),
        other @ Color255Rgb::Array(_) => panic!("{other:?}"),
    }
}

/// Whether `code` is one of the codes that say a definition was shadowed.
fn is_shadowed_definition(code: &Code) -> bool {
    matches!(
        code.id(),
        "core/shadowed_definition"
            | "core/shadowed_definition_worded"
            | "dimension/replaced_registration"
            | "item/overridden_by_a_higher_pack"
            | "material/variant_replaced"
    )
}

/// The findings of the registry with a code `code` accepts.
fn found(stack: &PackStack<Resource>, code: impl Fn(&Code) -> bool) -> Vec<Diagnostic> {
    stack
        .biomes_client()
        .diagnostics()
        .filter(|d| code(&d.code))
        .cloned()
        .collect()
}

/// The pack and the file a finding is at.
pub(super) fn file(diagnostic: &Diagnostic) -> (String, String) {
    (
        diagnostic.location.pack.as_ref().unwrap().name().to_owned(),
        diagnostic
            .location
            .path
            .as_ref()
            .unwrap()
            .as_str()
            .to_owned(),
    )
}

/// Whether `code` is the notice that a claiming document shadows lower packs.
fn is_claim(code: &Code) -> bool {
    code.is(&codes::BIOME_CLIENT_SHADOWS_LOWER_PACKS)
}

/// A top pack's `minecraft:plains` over a bottom pack's plains with a water appearance and a
/// desert.
fn top_plains_over_bottom_plains_and_desert() -> PackStack<Resource> {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![(
            "biomes/plains.client_biome.json",
            sky("minecraft:plains", "#111111"),
        )],
    );
    let bottom = pack(
        2,
        "bottom",
        PackOrigin::User,
        vec![
            (
                "biomes/plains.json",
                biome(
                    "1.21.130",
                    "minecraft:plains",
                    r##""minecraft:sky_color": {"sky_color": "#222222"}, "minecraft:water_appearance": {"surface_opacity": 0.5}"##,
                ),
            ),
            ("biomes/desert.json", sky("minecraft:desert", "#333333")),
        ],
    );
    stack(vec![top, bottom])
}

/// The highest pack's document wins whole: no component of the lower pack's is merged in.
#[test]
fn the_top_pack_s_client_biome_wins_whole() {
    let stack = top_plains_over_bottom_plains_and_desert();
    assert_eq!(
        sky_of(&stack, "minecraft:plains").as_deref(),
        Some("#111111")
    );
    let biomes = stack.biomes_client();
    let plains = biomes
        .get(&BiomeId::from_static("minecraft:plains"))
        .unwrap();
    assert_eq!(plains.components.len(), 1);
    assert_eq!(plains.origin().pack.name(), "top");
    assert_eq!(plains.origin().side, PackSide::Resource);
    assert_eq!(
        sky_of(&stack, "minecraft:desert").as_deref(),
        Some("#333333")
    );
    assert_eq!(biomes.len(), 2);
}

/// The lower pack's shadowed document is told as an information at its file, and nothing in
/// the stack is a warning.
#[test]
fn a_shadowed_client_biome_is_told_as_an_information() {
    let stack = top_plains_over_bottom_plains_and_desert();
    let shadowed = found(&stack, |c| c.id() == "core/shadowed_definition");
    assert_eq!(shadowed.len(), 1, "{shadowed:#?}");
    assert_eq!(shadowed[0].severity, Severity::Info);
    assert_eq!(
        file(&shadowed[0]),
        ("bottom".to_owned(), "biomes/plains.json".to_owned())
    );
    assert!(
        stack
            .biomes_client()
            .diagnostics()
            .all(|d| d.severity < Severity::Warning)
    );
}

/// A document that does not load claims nothing: the lower pack's is the biome's.
#[test]
fn a_document_that_does_not_load_claims_nothing() {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![(
            "biomes/plains.json",
            biome(
                "1.21.130",
                "minecraft:plains",
                r#""minecraft:sky_color": {}"#,
            ),
        )],
    );
    let bottom = pack(
        2,
        "bottom",
        PackOrigin::User,
        vec![("biomes/plains.json", sky("minecraft:plains", "#222222"))],
    );
    let stack = stack(vec![top, bottom]);
    assert_eq!(
        sky_of(&stack, "minecraft:plains").as_deref(),
        Some("#222222")
    );
    assert_eq!(stack.biomes_client().rejected().len(), 1);
    assert!(found(&stack, is_claim).is_empty());
    assert!(found(&stack, is_shadowed_definition).is_empty());
}

/// A stable document named `identifier` that loads but fails the client's component checks.
fn failing(identifier: &str) -> String {
    biome(
        "1.21.40",
        identifier,
        r#""minecraft:biome_music": {"volume_multiplier": 2}"#,
    )
}

/// A document the client's own component checks reject has already claimed its identifier: the
/// biome gets no client data, and the lower pack's document is shadowed. Written without its
/// namespace, it claims the upgraded identifier.
#[test]
fn a_document_failing_the_component_checks_still_claims_its_identifier() {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![("biomes/plains.json", failing("plains"))],
    );
    let bottom = pack(
        2,
        "bottom",
        PackOrigin::User,
        vec![("biomes/plains.json", sky("minecraft:plains", "#222222"))],
    );
    let stack = stack(vec![top, bottom]);
    assert_eq!(sky_of(&stack, "minecraft:plains"), None);
    assert!(stack.biomes_client().is_empty());
    assert_eq!(BiomeId::parse("plains"), BiomeId::parse("minecraft:plains"));
    let claims = found(&stack, is_claim);
    assert_eq!(claims.len(), 1, "{claims:#?}");
    // The client has no line for the shadowing: an information of ours.
    assert_eq!(claims[0].severity, Severity::Info);
    assert_eq!(file(&claims[0]).0, "top");
    let checks = found(&stack, |c| c.id() == "biome_client/volume");
    assert_eq!(checks.len(), 1, "{checks:#?}");
    assert_eq!(checks[0].severity, Severity::Error);
    assert_eq!(
        checks[0].location.json_path.to_string(),
        "minecraft:client_biome/components/minecraft:biome_music/volume_multiplier"
    );
    // Beside the claim the lower pack's document says it is the shadowed one.
    let shadowed = found(&stack, |c| c.id() == "core/shadowed_definition");
    assert_eq!(shadowed.len(), 1, "{shadowed:#?}");
    assert_eq!(shadowed[0].severity, Severity::Info);
    assert_eq!(file(&shadowed[0]).0, "bottom");
}

/// The failing document below a loading one shadows nothing.
#[test]
fn a_document_failing_the_component_checks_below_shadows_nothing() {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![("biomes/plains.json", sky("minecraft:plains", "#111111"))],
    );
    let bottom = pack(
        2,
        "bottom",
        PackOrigin::User,
        vec![("biomes/plains.json", failing("minecraft:plains"))],
    );
    let stack = stack(vec![top, bottom]);
    assert_eq!(
        sky_of(&stack, "minecraft:plains").as_deref(),
        Some("#111111")
    );
    assert!(found(&stack, is_claim).is_empty());
}

/// Only `.json` files below `biomes/` are client biomes. A file in a sub-folder is read: the
/// walk's recursion flag is `false`, and a pack outside the app package recurses ("not
/// recursive" is the family's reading of that flag).
#[test]
fn only_json_files_below_biomes_are_client_biomes() {
    let only = pack(
        1,
        "only",
        PackOrigin::User,
        vec![
            ("biomes/plains.txt", sky("minecraft:plains", "#111111")),
            ("biomes/plains.json5", sky("minecraft:plains", "#111111")),
            ("biomes/sub/desert.json", sky("minecraft:desert", "#222222")),
            ("biomes/short.json", sky("myns:short", "#333333")),
            ("biome/elsewhere.json", sky("myns:elsewhere", "#444444")),
            ("glade.json", sky("myns:root", "#555555")),
        ],
    );
    let stack = stack(vec![only]);
    assert_eq!(sky_of(&stack, "minecraft:plains"), None);
    assert_eq!(
        sky_of(&stack, "minecraft:desert").as_deref(),
        Some("#222222")
    );
    assert_eq!(sky_of(&stack, "myns:short").as_deref(), Some("#333333"));
    assert_eq!(stack.biomes_client().len(), 2);
    assert!(stack.biomes_client().rejected().is_empty());
}

/// Client biomes are a resource stack's; a behaviour pack is no member of one, and its
/// `biomes/` holds server biomes.
#[test]
fn a_behavior_pack_s_biomes_are_no_client_biomes() {
    let text = manifest(1, "data").replace("resources", "data");
    let files = vec![
        ("manifest.json".to_owned(), text.into_bytes()),
        (
            "biomes/x.json".to_owned(),
            sky("myns:x", "#111111").into_bytes(),
        ),
    ];
    let files = files
        .into_iter()
        .map(|(path, bytes)| (bedrock_addon::storage::PackPath::new(&path).unwrap(), bytes));
    let behavior = Pack::from_files(files, &bedrock_addon::pack::OpenOptions::default()).unwrap();
    assert!(PackStack::<Resource>::of([behavior.clone()], LoadOptions::default()).is_err());
    // On its own side the file is a server biome that does not load, never a client biome.
    let stack = PackStack::<Behavior>::of([behavior], LoadOptions::default()).unwrap();
    #[cfg(feature = "biome_server")]
    assert!(stack.biomes_server().is_empty());
    drop(stack);
}

/// Of two or more documents of one identifier in one pack the first by file name wins, and the
/// others are told as an information each. The game keeps the file its directory walk meets
/// first, an order of the file system; we take the name order, which is the same on every
/// machine.
#[test]
fn the_first_document_by_name_wins_within_one_pack() {
    let only = pack(
        1,
        "only",
        PackOrigin::User,
        vec![
            ("biomes/b.json", sky("minecraft:plains", "#bbbbbb")),
            ("biomes/a.json", sky("minecraft:plains", "#aaaaaa")),
            ("biomes/c.json", sky("minecraft:plains", "#cccccc")),
        ],
    );
    let stack = stack(vec![only]);
    assert_eq!(
        sky_of(&stack, "minecraft:plains").as_deref(),
        Some("#aaaaaa")
    );
    let duplicates = found(&stack, |c| c.id() == "core/duplicate_identifier");
    assert_eq!(duplicates.len(), 2, "{duplicates:#?}");
    // The client has no line for it: an information of ours.
    assert!(duplicates.iter().all(|d| d.severity == Severity::Info));
    let files: Vec<String> = duplicates.iter().map(|d| file(d).1).collect();
    assert_eq!(files, ["biomes/b.json", "biomes/c.json"]);
    assert!(found(&stack, is_shadowed_definition).is_empty());
}

/// A beta document named `identifier`.
fn beta_document(identifier: &str) -> String {
    document(
        "beta",
        &format!(r#"{{"description": {{"identifier": "{identifier}"}}, "components": {{}}}}"#),
    )
}

#[test]
fn a_base_game_pack_s_beta_document_goes_to_the_beta_registry() {
    let vanilla = pack(
        1,
        "vanilla",
        PackOrigin::Package,
        vec![("biomes/beta.json", beta_document("myns:beta"))],
    );
    let stack = stack(vec![vanilla]);
    let biomes = stack.biomes_client();
    assert!(biomes.is_empty());
    let beta = biomes.beta().expect("a beta registry");
    assert!(beta.get(&BiomeId::from_static("myns:beta")).is_some());
}

#[test]
fn a_user_pack_s_beta_document_needs_the_beta_apis() {
    let user = pack(
        2,
        "user",
        PackOrigin::User,
        vec![("biomes/beta.json", beta_document("myns:beta"))],
    );
    let stack = stack(vec![user]);
    assert_eq!(stack.biomes_client().rejected().len(), 1);
}

/// A document written at its default path is read back by the walk.
#[test]
fn a_client_biome_at_its_default_path_is_read_back() {
    let built = BiomeClient::new(BiomeId::from_static("demo:glade"));
    let path = built.default_path();
    let only = pack(
        1,
        "only",
        PackOrigin::User,
        vec![(path.as_str(), built.to_json().unwrap())],
    );
    let stack = stack(vec![only]);
    let biomes = stack.biomes_client();
    let loaded = biomes
        .get(&BiomeId::from_static("demo:glade"))
        .expect("loaded");
    assert_eq!(*loaded.value(), built);
}

/// A `minecraft:` client biome is written to `biomes/<name>.json`, which every pack's walk
/// reads; a base-game pack reads no other place.
#[test]
fn a_minecraft_client_biome_at_its_default_path_is_read_by_every_pack() {
    let id = BiomeId::from_static("minecraft:plains");
    let built = BiomeClient::new(id.clone());
    let path = built.default_path();
    for origin in [PackOrigin::Package, PackOrigin::User] {
        let only = pack(
            1,
            "only",
            origin,
            vec![(path.as_str(), built.to_json().unwrap())],
        );
        let stack = stack(vec![only]);
        let biomes = stack.biomes_client();
        assert_eq!(*biomes.get(&id).expect("loaded").value(), built);
    }
}

/// A second document of an identifier in one pack was parsed (and logged) before the client
/// ignored it: its parse findings stay, and the component checks never run on it.
#[test]
fn a_second_document_in_one_pack_keeps_its_parse_findings() {
    let only = pack(
        1,
        "only",
        PackOrigin::User,
        vec![
            ("biomes/a.json", sky("minecraft:plains", "#aaaaaa")),
            (
                "biomes/b.json",
                biome(
                    "1.21.130",
                    "minecraft:plains",
                    r#""minecraft:sky_color": {"sky_color": [300, 0, 0]}, "minecraft:biome_music": {"volume_multiplier": 2.0}"#,
                ),
            ),
        ],
    );
    let stack = stack(vec![only]);
    assert_eq!(
        sky_of(&stack, "minecraft:plains").as_deref(),
        Some("#aaaaaa")
    );
    let duplicates = found(&stack, |c| c.id() == "core/duplicate_identifier");
    assert_eq!(duplicates.len(), 1, "{duplicates:#?}");
    assert_eq!(file(&duplicates[0]).1, "biomes/b.json");
    // The parse's information: a colour channel above 255, clamped.
    let clamped = found(&stack, |c| c.id() == "core/invalid_value");
    assert_eq!(clamped.len(), 1, "{clamped:#?}");
    assert_eq!(clamped[0].severity, Severity::Info);
    assert_eq!(file(&clamped[0]).1, "biomes/b.json");
    assert!(
        stack
            .biomes_client()
            .diagnostics()
            .all(|d| d.severity < Severity::Error),
        "the loser's component checks do not run"
    );
    assert!(stack.biomes_client().rejected().is_empty());
}

/// A document at `file` that fails the client's component checks.
fn failing_at(file: &'static str) -> (&'static str, String) {
    (
        file,
        biome(
            "1.21.130",
            "minecraft:plains",
            r#""minecraft:biome_music": {"volume_multiplier": 2.0}"#,
        ),
    )
}

/// The client checks the components of the document that claims the identifier, and of no
/// other: a shadowed document that would fail them raises nothing.
#[test]
fn a_shadowed_document_is_not_component_checked() {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![("biomes/plains.json", sky("minecraft:plains", "#111111"))],
    );
    let bottom = pack(
        2,
        "bottom",
        PackOrigin::User,
        vec![failing_at("biomes/plains.json")],
    );
    let stack = stack(vec![top, bottom]);
    assert_eq!(
        sky_of(&stack, "minecraft:plains").as_deref(),
        Some("#111111")
    );
    assert!(stack.biomes_client().rejected().is_empty());
    let all: Vec<_> = stack.biomes_client().diagnostics().collect();
    assert_eq!(all.len(), 1, "{all:#?}");
    assert_eq!(all[0].code.id(), "core/shadowed_definition");
    assert_eq!(file(all[0]).0, "bottom");
}

/// The same document on top is the claiming one: it is checked, fails, and still shadows the
/// lower pack's, which tells its own information beside the claim's.
#[test]
fn the_claiming_document_is_component_checked_and_still_shadows() {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![failing_at("biomes/plains.json")],
    );
    let bottom = pack(
        2,
        "bottom",
        PackOrigin::User,
        vec![("biomes/plains.json", sky("minecraft:plains", "#222222"))],
    );
    let stack = stack(vec![top, bottom]);
    assert!(stack.biomes_client().is_empty());
    assert_eq!(stack.biomes_client().rejected().len(), 1);
    let checks: Vec<_> = stack
        .biomes_client()
        .diagnostics()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert_eq!(checks.len(), 1, "{checks:#?}");
    assert_eq!(
        checks[0].location.json_path.to_string(),
        "minecraft:client_biome/components/minecraft:biome_music/volume_multiplier"
    );
    assert_eq!(
        file(checks[0]),
        ("top".to_owned(), "biomes/plains.json".to_owned())
    );
    let shadowed = found(&stack, |c| c.id() == "core/shadowed_definition");
    assert_eq!(shadowed.len(), 1, "{shadowed:#?}");
    assert_eq!(shadowed[0].severity, Severity::Info);
    assert_eq!(
        file(&shadowed[0]),
        ("bottom".to_owned(), "biomes/plains.json".to_owned())
    );
    let claims = found(&stack, is_claim);
    assert_eq!(claims.len(), 1, "{claims:#?}");
    assert_eq!(claims[0].severity, Severity::Info);
    assert_eq!(file(&claims[0]).0, "top");
    assert_eq!(stack.biomes_client().diagnostics().count(), 3);
}

/// The client's component checks run at load and the lookup of the biome at link, so a
/// document for a biome the server does not send gets the component error. The game looks the
/// biome up first and stops there with "Loaded client biome but no biome with that name exists:
/// %s", so it never checks the components of such a document.
#[test]
fn a_document_for_an_unknown_biome_is_still_component_checked() {
    let only = pack(
        1,
        "only",
        PackOrigin::User,
        vec![(
            "biomes/nowhere.json",
            biome(
                "1.21.130",
                "myns:nowhere",
                r#""minecraft:biome_music": {"volume_multiplier": 2.0}"#,
            ),
        )],
    );
    let stack = stack(vec![only]);
    assert!(stack.biomes_client().is_empty());
    let all: Vec<_> = stack.biomes_client().diagnostics().collect();
    assert_eq!(all.len(), 1, "{all:#?}");
    assert_eq!(all[0].code.id(), "biome_client/volume");
    assert_eq!(all[0].severity, Severity::Error);
    assert_eq!(
        all[0].code.to_string(),
        "Volume multiplier must be between 0 and 1, inclusive."
    );
    assert_eq!(
        all[0].location.json_path.to_string(),
        "minecraft:client_biome/components/minecraft:biome_music/volume_multiplier"
    );
}

/// The pack of the effective beta document `identifier`.
fn beta_pack_of(stack: &PackStack<Resource>, identifier: &str) -> Option<String> {
    let beta = stack.biomes_client().beta()?;
    let document = beta.get(&BiomeId::parse(identifier))?;
    Some(document.origin().pack.name().to_owned())
}

/// The highest pack that has a loadable document for an identifier wins the whole identifier,
/// and a lower pack is not consulted even when the winner is later rejected by the component
/// checks. The claim is by identifier, whatever `format_version` the lower document has: a beta
/// document below a failed claim is as shadowed as a stable one.
#[test]
fn a_failed_claim_keeps_a_lower_beta_document_out() {
    let top = pack(
        1,
        "top",
        PackOrigin::User,
        vec![("biomes/b.json", failing("myns:b"))],
    );
    let vanilla = pack(
        2,
        "vanilla",
        PackOrigin::Package,
        vec![("biomes/b.json", beta_document("myns:b"))],
    );
    let stack = stack(vec![top, vanilla]);
    assert!(stack.biomes_client().is_empty());
    assert_eq!(beta_pack_of(&stack, "myns:b"), None);
    let claims = found(&stack, is_claim);
    assert_eq!(claims.len(), 1, "{claims:#?}");
    assert_eq!(claims[0].severity, Severity::Info);
    assert_eq!(
        file(&claims[0]),
        ("top".to_owned(), "biomes/b.json".to_owned())
    );
}

/// The stack of three packs holding `top`, `middle` and `low` as `biomes/b.json`.
fn three_layers(top: String, middle: String, low: String) -> PackStack<Resource> {
    stack(vec![
        pack(1, "top", PackOrigin::User, vec![("biomes/b.json", top)]),
        pack(
            2,
            "middle",
            PackOrigin::Package,
            vec![("biomes/b.json", middle)],
        ),
        pack(3, "low", PackOrigin::Package, vec![("biomes/b.json", low)]),
    ])
}

/// A stable document and a beta one below a failed claim, in either order: neither is used,
/// and the claim is reported once.
#[test]
fn a_failed_claim_keeps_every_lower_document_out() {
    let loaded = three_layers(
        failing("myns:b"),
        sky("myns:b", "#222222"),
        beta_document("myns:b"),
    );
    assert_eq!(sky_of(&loaded, "myns:b"), None);
    assert_eq!(beta_pack_of(&loaded, "myns:b"), None);
    let claims = found(&loaded, is_claim);
    assert_eq!(claims.len(), 1, "{claims:#?}");
    let loaded = three_layers(
        failing("myns:b"),
        beta_document("myns:b"),
        sky("myns:b", "#333333"),
    );
    assert_eq!(sky_of(&loaded, "myns:b"), None);
    assert_eq!(beta_pack_of(&loaded, "myns:b"), None);
}

/// A failed claim in the middle shadows nothing above it: the top beta document stays.
#[test]
fn a_failed_claim_in_the_middle_shadows_nothing_above_it() {
    let loaded = stack(vec![
        pack(
            1,
            "top",
            PackOrigin::Package,
            vec![("biomes/b.json", beta_document("myns:b"))],
        ),
        pack(
            2,
            "middle",
            PackOrigin::User,
            vec![("biomes/b.json", failing("myns:b"))],
        ),
        pack(
            3,
            "low",
            PackOrigin::Package,
            vec![("biomes/b.json", sky("myns:b", "#333333"))],
        ),
    ]);
    assert_eq!(beta_pack_of(&loaded, "myns:b").as_deref(), Some("top"));
    assert_eq!(sky_of(&loaded, "myns:b"), None);
    assert!(found(&loaded, is_claim).is_empty());
}

/// The game's walk over `biomes` takes a recursion flag set to false; the flag is overridden
/// for a pack: a directory pack outside the app package is walked with its sub-folders, a pack
/// shipped in the app package flat.
#[test]
fn a_sub_folder_of_biomes_is_read_in_a_user_pack_and_not_in_a_base_game_pack() {
    let files = || {
        vec![
            ("biomes/flat.json", sky("myns:flat", "#111111")),
            ("biomes/sub/nested.json", sky("myns:nested", "#222222")),
            ("biomes/sub/deeper/far.json", sky("myns:far", "#333333")),
        ]
    };
    let user = stack(vec![pack(1, "user", PackOrigin::User, files())]);
    assert_eq!(user.biomes_client().len(), 3);
    let shipped = stack(vec![pack(1, "vanilla", PackOrigin::Package, files())]);
    assert_eq!(sky_of(&shipped, "myns:flat").as_deref(), Some("#111111"));
    assert_eq!(shipped.biomes_client().len(), 1);
    assert!(shipped.biomes_client().rejected().is_empty());
    assert_eq!(shipped.biomes_client().diagnostics().count(), 0);
}
