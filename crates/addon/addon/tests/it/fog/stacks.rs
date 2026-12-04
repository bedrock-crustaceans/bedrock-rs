//! The resource stacks the fog tests load: in-memory packs of `(path, text)` files.

use std::sync::Arc;

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::StackSet;
use uuid::Uuid;

/// A format-2 resource-pack manifest with UUID `n` and `min_engine_version` `version` (JSON).
fn manifest_at(n: u128, version: &str) -> String {
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "pack {n}", "description": "", "uuid": "{}",
              "version": [1, 0, 0], "min_engine_version": {version} }},
  "modules": [{{ "type": "resources", "uuid": "{}", "version": [1, 0, 0] }}]
}}"#,
        Uuid::from_u128(n),
        Uuid::from_u128(n | 0xffff_0000_0000_0000_0000),
    )
}

/// A stack set read from in-memory resource packs, each a list of `(path, text)` files,
/// highest priority first (`p0`, `p1`, …); each pack gets a manifest at `min_engine_version`
/// 1.21.100 (pack `i` has UUID `i + 1`).
pub fn stacks(resource: &[&[(&str, &str)]]) -> StackSet {
    stacks_with(resource, false)
}

/// [`stacks`], keeping the shadowed definitions as layers when `keep_shadowed`.
pub fn stacks_with(resource: &[&[(&str, &str)]], keep_shadowed: bool) -> StackSet {
    use crate::fog::responder::{Order, Responder};
    use bedrock_addon::load::{RepositoryLoader, RootId, Source, StackLoader, StackOptions};
    use bedrock_addon::pack::{OpenOptions, PackOrigin, WorldPacks};

    let mut responder = Responder::new(Order::Issue);
    let mut list = Vec::new();
    for (index, files) in resource.iter().enumerate() {
        let n = index as u128 + 1;
        responder.file(
            1,
            &format!("p{index}/manifest.json"),
            manifest_at(n, "[1, 21, 100]"),
        );
        for (path, text) in *files {
            responder.file(1, &format!("p{index}/{path}"), (*text).to_string());
        }
        list.push(format!(
            r#"{{"pack_id": "{}", "version": [1, 0, 0]}}"#,
            Uuid::from_u128(n)
        ));
    }
    let mut repository = RepositoryLoader::new(
        vec![Source::Directory {
            root: RootId(1),
            origin: PackOrigin::World,
        }],
        OpenOptions::default(),
    );
    let repository = responder.drive(&mut repository);
    let resource = format!("[{}]", list.join(", "));
    let world = WorldPacks::parse(Some(b"[]"), Some(resource.as_bytes())).unwrap();
    let options = LoadOptions {
        #[cfg(feature = "molang")]
        molang: Some(Arc::new(bedrock_addon::molang::MolangCheck::new())),
        keep_shadowed,
        ..LoadOptions::default()
    };
    let _ = Arc::<()>::new;
    let set = repository.stacks(&world, options);
    let mut loader = StackLoader::new(set, StackOptions::default());
    responder.drive(&mut loader)
}
