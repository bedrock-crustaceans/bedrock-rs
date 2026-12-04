//! The in-memory stacks of the animation stack tests: behaviour and resource packs of files,
//! one of which may carry its own manifest and select a subpack.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon::load::LoadOptions;
use uuid::Uuid;

/// A stack set read from in-memory packs: `behavior` and `resource` packs, each a list of
/// `(path, text)` files, highest priority first; each pack gets a manifest at
/// `min_engine_version` 1.21.0.
pub fn stacks(
    behavior: &[&[(&str, &str)]],
    resource: &[&[(&str, &str)]],
) -> bedrock_addon::pack::StackSet {
    use crate::animation::responder::{Order, Responder, manifest};
    use bedrock_addon::load::{RepositoryLoader, RootId, Source, StackLoader, StackOptions};
    use bedrock_addon::pack::{OpenOptions, PackOrigin, WorldPacks};

    let mut responder = Responder::new(Order::Issue);
    let mut n = 0_u128;
    let mut lists = [Vec::new(), Vec::new()];
    for (side, (packs, module)) in [(behavior, "data"), (resource, "resources")]
        .into_iter()
        .enumerate()
    {
        for files in packs {
            n += 1;
            // `("manifest.json", text)` replaces the generated manifest; `("@subpack", name)`
            // activates that subpack in the world's pack list.
            if !files.iter().any(|(path, _)| *path == "manifest.json") {
                responder.file(1, &format!("p{n}/manifest.json"), manifest(n, module));
            }
            let mut subpack = String::new();
            for (path, text) in *files {
                if *path == "@subpack" {
                    subpack = format!(r#", "subpack": "{text}""#);
                    continue;
                }
                responder.file(1, &format!("p{n}/{path}"), (*text).to_string());
            }
            lists[side].push(format!(
                r#"{{"pack_id": "{}", "version": [1, 0, 0]{subpack}}}"#,
                Uuid::from_u128(n)
            ));
        }
    }
    let mut repository = RepositoryLoader::new(
        vec![Source::Directory {
            root: RootId(1),
            origin: PackOrigin::World,
        }],
        OpenOptions::default(),
    );
    let repository = responder.drive(&mut repository);
    let behavior = format!("[{}]", lists[0].join(", "));
    let resource = format!("[{}]", lists[1].join(", "));
    let world = WorldPacks::parse(Some(behavior.as_bytes()), Some(resource.as_bytes())).unwrap();
    let set = repository.stacks(&world, LoadOptions::default());
    let mut loader = StackLoader::new(set, StackOptions::default());
    responder.drive(&mut loader)
}
