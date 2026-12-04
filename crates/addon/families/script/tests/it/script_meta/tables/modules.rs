//! The committed module catalog against the published metadata of v1.26.50.4: its modules,
//! their versions, stubs and wrappers, peers and the versions only the engine serves.

use bedrock_addon_core::version::SemVersion;
use bedrock_addon_family_script::meta::{self, Channel, ModuleShape, ModuleVersion, PeerReq};

fn version_text(version: &ModuleVersion) -> String {
    SemVersion::from(version).to_string()
}

fn versions(module: &str) -> Vec<String> {
    meta::module(module)
        .unwrap()
        .versions
        .iter()
        .map(version_text)
        .collect()
}

fn find_version(module: &str, version: &str) -> &'static ModuleVersion {
    meta::module(module)
        .unwrap()
        .versions
        .iter()
        .find(|v| version_text(v) == version)
        .unwrap_or_else(|| panic!("{module} {version}"))
}

type PeerSummary = (String, Vec<String>, bool, Option<String>);

fn peer_summary(peers: &[PeerReq]) -> Vec<PeerSummary> {
    peers
        .iter()
        .map(|p| {
            (
                p.module.to_owned(),
                p.versions.iter().map(|v| (*v).to_owned()).collect(),
                p.types_only,
                p.wrapper_name.map(str::to_owned),
            )
        })
        .collect()
}

fn common_peer(version: &str) -> PeerSummary {
    (
        "@minecraft/common".to_owned(),
        vec![version.to_owned()],
        false,
        None,
    )
}

fn vanilla_data_peer() -> PeerSummary {
    (
        "@minecraft/vanilla-data".to_owned(),
        vec!["1.20.70".to_owned()],
        true,
        None,
    )
}

fn server_peer(versions: &[&str], wrapper: Option<&str>) -> PeerSummary {
    (
        "@minecraft/server".to_owned(),
        versions.iter().map(|v| (*v).to_owned()).collect(),
        false,
        wrapper.map(str::to_owned),
    )
}

#[test]
fn the_catalog_carries_the_published_metadata_tag() {
    assert_eq!(meta::samples_tag(), "v1.26.50.4");
}

#[test]
fn the_eleven_modules_are_sorted_by_name_with_their_uuids() {
    let modules: Vec<(&str, String)> = meta::modules()
        .iter()
        .map(|m| (m.name, uuid::Uuid::from_u128(m.uuid).to_string()))
        .collect();
    assert_eq!(
        modules,
        [
            ("@minecraft/common", "77ec12b4-1b2b-4c98-8d34-d1cd63f849d5"),
            (
                "@minecraft/debug-utilities",
                "1796ea86-0daf-4409-99ee-fd6467cf1203"
            ),
            (
                "@minecraft/diagnostics",
                "b7b26c0f-2267-4713-8534-51ca98c51ee9"
            ),
            ("@minecraft/server", "b26a4d4c-afdf-4690-88f8-931846312678"),
            (
                "@minecraft/server-admin",
                "53d7f2bf-bf9c-49c4-ad1f-7c803d947920"
            ),
            (
                "@minecraft/server-bindings",
                "0196a2fa-8fb5-79a7-b29e-ce3cbc644f82"
            ),
            (
                "@minecraft/server-gametest",
                "6f4b6893-1bb6-42fd-b458-7fa3d0c89616"
            ),
            (
                "@minecraft/server-graphics",
                "3c7acfd1-b8e2-48a3-98af-cfeb489d1457"
            ),
            (
                "@minecraft/server-net",
                "777b1798-13a6-401c-9cba-0cf17e31a81b"
            ),
            (
                "@minecraft/server-ui",
                "2bd50a27-ab5f-4f40-a596-3641627c635e"
            ),
            (
                "@minecraft/server-ui-bindings",
                "ceded7ee-4d9d-4bcc-badf-0ecddb8e238a"
            ),
        ]
        .map(|(name, uuid)| (name, uuid.to_owned()))
    );
}

#[test]
fn a_module_is_found_by_its_exact_name() {
    assert_eq!(
        meta::module("@minecraft/server-net").map(|m| m.name),
        Some("@minecraft/server-net")
    );
    assert!(meta::module("@minecraft/server-editor").is_none());
    assert!(
        meta::module("@Minecraft/Server").is_none(),
        "names compare exactly"
    );
}

#[test]
fn a_module_is_found_by_its_uuid_in_either_case() {
    // The only upper-case UUID in the files is found from either case.
    let upper = uuid::Uuid::parse_str("2BD50A27-AB5F-4F40-A596-3641627C635E").unwrap();
    assert_eq!(
        meta::module_by_uuid(upper).map(|m| m.name),
        Some("@minecraft/server-ui")
    );
    assert!(meta::module_by_uuid(uuid::Uuid::nil()).is_none());
}

#[test]
fn each_module_ships_the_versions_of_the_tag() {
    let mut server: Vec<String> = (0..=19).map(|minor| format!("1.{minor}.0")).collect();
    server.extend((0..=10).map(|minor| format!("2.{minor}.0")));
    server.push("2.11.0-beta".to_owned());
    assert_eq!(versions("@minecraft/server"), server);
    assert_eq!(versions("@minecraft/server-bindings"), server);
    let ui = [
        "1.0.0",
        "1.1.0",
        "1.2.0",
        "1.3.0",
        "2.0.0",
        "2.1.0",
        "2.2.0",
        "2.3.0-beta",
    ];
    assert_eq!(versions("@minecraft/server-ui"), ui);
    assert_eq!(versions("@minecraft/server-ui-bindings"), ui);
    assert_eq!(
        versions("@minecraft/common"),
        ["1.0.0", "1.1.0", "1.2.0", "1.3.0"]
    );
    assert_eq!(
        versions("@minecraft/server-graphics"),
        ["1.0.0", "1.1.0-beta"]
    );
    for module in [
        "@minecraft/server-admin",
        "@minecraft/server-gametest",
        "@minecraft/server-net",
        "@minecraft/debug-utilities",
        "@minecraft/diagnostics",
    ] {
        assert_eq!(versions(module), ["1.0.0-beta"], "{module}");
    }
    let total: usize = meta::modules().iter().map(|m| m.versions.len()).sum();
    assert_eq!(total, 91);
}

#[test]
fn versions_are_in_version_order_with_one_beta_last() {
    for module in meta::modules() {
        let sems: Vec<SemVersion> = module.versions.iter().map(SemVersion::from).collect();
        assert!(
            sems.windows(2).all(|pair| pair[0] < pair[1]),
            "{}",
            module.name
        );
        let betas: Vec<usize> = module
            .versions
            .iter()
            .enumerate()
            .filter(|(_, v)| v.channel == Channel::Beta)
            .map(|(i, _)| i)
            .collect();
        assert!(betas.len() <= 1, "{}", module.name);
        if let Some(&beta) = betas.first() {
            assert_eq!(beta, module.versions.len() - 1, "{}", module.name);
            assert_eq!(module.versions[beta].pre, Some("beta"));
        }
    }
}

#[test]
fn stubs_point_at_the_same_version_of_their_bindings() {
    // `server` 2.11.0-beta points at index 31 of `server-bindings`.
    let server = meta::module("@minecraft/server").unwrap();
    assert_eq!(
        server.shape,
        ModuleShape::Stub {
            parent: "@minecraft/server-bindings"
        }
    );
    let beta = find_version("@minecraft/server", "2.11.0-beta");
    assert_eq!(beta.parent_version, Some(31));
    for stub in meta::modules() {
        let ModuleShape::Stub { parent } = stub.shape else {
            continue;
        };
        let parent = meta::module(parent).unwrap();
        for version in stub.versions {
            let index = usize::from(version.parent_version.unwrap());
            assert_eq!(version_text(&parent.versions[index]), version_text(version));
        }
    }
}

#[test]
fn a_stub_s_wrapper_module_follows_its_major() {
    assert_eq!(
        find_version("@minecraft/server", "1.19.0").wrapper,
        Some("@minecraft/server-bindings-v1-wrapper")
    );
    assert_eq!(
        find_version("@minecraft/server", "2.10.0").wrapper,
        Some("@minecraft/server-bindings-v2-wrapper")
    );
    assert_eq!(
        find_version("@minecraft/server", "2.11.0-beta").wrapper,
        Some("@minecraft/server-bindings-wrapper")
    );
    assert_eq!(
        find_version("@minecraft/server-ui", "1.3.0").wrapper,
        Some("@minecraft/server-ui-bindings-v1-wrapper")
    );
    assert_eq!(
        find_version("@minecraft/server-ui", "2.3.0-beta").wrapper,
        Some("@minecraft/server-ui-bindings-wrapper")
    );
    assert_eq!(
        find_version("@minecraft/server-bindings", "2.10.0").wrapper,
        None
    );
}

#[test]
fn a_stub_inherits_its_bindings_peers() {
    // `server-bindings` ≤ 1.17.0: common 1.2.0; from 1.18.0 also vanilla-data; the stub
    // inherits them.
    assert_eq!(
        peer_summary(find_version("@minecraft/server", "1.17.0").peers),
        [common_peer("1.2.0")]
    );
    assert_eq!(
        peer_summary(find_version("@minecraft/server", "1.18.0").peers),
        [common_peer("1.2.0"), vanilla_data_peer()]
    );
}

#[test]
fn a_stub_s_own_peer_replaces_its_bindings_peer() {
    // `server-ui 2.2.0` peers common [1.0.0] and server [2.0.0] with the
    // stub's `wrapperName`.
    assert_eq!(
        peer_summary(find_version("@minecraft/server-ui", "2.2.0").peers),
        [
            common_peer("1.0.0"),
            server_peer(&["2.0.0"], Some("@minecraft/server-wrapper"))
        ]
    );
    assert_eq!(
        peer_summary(find_version("@minecraft/server-ui-bindings", "2.2.0").peers),
        [common_peer("1.0.0"), server_peer(&["2.0.0"], None)]
    );
    // The beta stub's own `server [2.0.0]` replaces its bindings' `server [2.0.0,
    // 2.11.0-beta]` the same way.
    assert_eq!(
        peer_summary(find_version("@minecraft/server-ui-bindings", "2.3.0-beta").peers),
        [
            common_peer("1.0.0"),
            server_peer(&["2.0.0", "2.11.0-beta"], None)
        ]
    );
    assert_eq!(
        peer_summary(find_version("@minecraft/server-ui", "2.3.0-beta").peers),
        [
            common_peer("1.0.0"),
            server_peer(&["2.0.0"], Some("@minecraft/server-wrapper"))
        ]
    );
}

#[test]
fn a_native_module_keeps_its_own_peers() {
    // `server-net`: its own peers, `server-admin` among them.
    assert_eq!(
        peer_summary(find_version("@minecraft/server-net", "1.0.0-beta").peers),
        [
            common_peer("1.0.0"),
            server_peer(&["1.17.0", "2.0.0"], None),
            (
                "@minecraft/server-admin".to_owned(),
                vec!["1.0.0-beta".to_owned()],
                false,
                None
            )
        ]
    );
}

#[test]
fn a_shipped_version_converts_to_a_sem_version() {
    let beta = find_version("@minecraft/server", "2.11.0-beta");
    assert_eq!(
        SemVersion::from(beta),
        SemVersion::parse("2.11.0-beta").unwrap()
    );
    assert!(SemVersion::from(beta).is_pre_release());
    let release = find_version("@minecraft/common", "1.2.0");
    assert_eq!(SemVersion::from(release), SemVersion::new(1, 2, 0));
}

#[test]
fn the_engine_only_versions_are_listed() {
    // `ENGINE_ONLY` (v1.26.50.4).
    assert_eq!(
        meta::engine_only(),
        [
            ("@minecraft/server", "3.0.0-alpha"),
            ("@minecraft/server", "2.11.0-internal"),
            ("@minecraft/server-editor-bindings", "0.1.0-beta"),
        ]
    );
}
