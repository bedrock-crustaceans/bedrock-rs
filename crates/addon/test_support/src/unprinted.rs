//! What the `Debug` of the loaded collections leaves out, read through public accessors, so
//! that the comparison of two loads sees it ([`snapshot`](crate::snapshot), "What the text does
//! not show"). Each value gives one [`Unprinted`](crate::snapshot::Unprinted): its name and the
//! part its `Debug` is silent about.
//!
//! Two sorts. Five values of single families (a material's variants, what a geometry
//! inherits, a jigsaw metadata body, a structure's layout, what a UI definition inherits).
//! And every registry and path map: their `Debug` prints the effective documents, and of a
//! registry's beta registry the identifiers of the effective ones. `registries` gives one
//! value per registry and path map with the whole table behind it, from
//! `Registry::all_layers` and `Files::all_layers`: every identifier or path anything is kept
//! of, whether or not it has an effective document, with every layer in order; the same of
//! the beta registry, with its rejected files and findings.
//!
//! It names the families of `bedrock_addon`, which this crate does not depend on, so it is the
//! macro [`unprinted!`](macro@crate::unprinted), expanded in the test crate that names it: each
//! family's block is behind `#[cfg(feature = "<family>")]`, which that crate's features decide
//! (`bedrock_addon`'s own, or the forwards of `bedrock_addon_std`, all on for its tests). With
//! a partial feature set the values of the families compiled in are compared, whatever the
//! others are.
//!
//! Three of the five values are of documents in a registry or a path map, and a layer that
//! is not effective is of the same type: one function per type gives the part its `Debug`
//! leaves out (`body_of`, `bytes_of`, `inherited_by`), for the effective document's value and
//! for every other layer in the table alike.
//!
//! `registries` lists the accessors by hand. `bedrock_addon`'s determinism tests check the list
//! against the stacks: every registry and path map their `Debug` shows, at any depth, is one
//! the macro gave a value for (`every_registry_and_path_map_gives_its_unprinted_part`).

/// The items `of(set: &StackSet) -> Vec<Unprinted>`, the parts the `Debug` of a loaded set's
/// collections leaves out, in the order of [`KINDS`](crate::snapshot::KINDS); and
/// `KINDS` and `LAYERS`, re-exported. Expand it in a module of its own:
/// `mod unprinted { bedrock_addon_test_support::unprinted!(); }`.
#[macro_export]
macro_rules! unprinted {
    () => {
        pub use $crate::snapshot::{KINDS, LAYERS};

        use std::fmt::{Debug, Write as _};

        use bedrock_addon::document::{Content, Definition, Document, Files, Registry};
        use bedrock_addon::pack::StackSet;
        use $crate::snapshot::Unprinted;

        /// The parts the `Debug` of `set`'s collections leaves out, in the order of [`KINDS`] and
        /// within a kind in the collection's own order.
        #[allow(
            unused_variables,
            reason = "a build without a family has no block that reads the set"
        )]
        pub fn of(set: &StackSet) -> Vec<Unprinted> {
            let mut found = Vec::new();
            // A material prints how many variants it has: the names, its own and the inherited ones,
            // one per line.
            #[cfg(feature = "material")]
            {
                use bedrock_addon::families::material::MaterialGroupKind;
                let materials = set.resource.materials();
                for kind in [
                    MaterialGroupKind::Common,
                    MaterialGroupKind::Fancy,
                    MaterialGroupKind::Sad,
                ] {
                    for material in materials.group(kind).iter() {
                        let variants: Vec<&str> = material.variants().collect();
                        found.push(Unprinted::new(
                            format!(
                                "the variants of material {} of the {kind:?} group",
                                material.name
                            ),
                            variants.join("\n"),
                        ));
                    }
                }
            }
            // What a geometry inherits prints as an identifier and two numbers: every geometry of
            // the chain with its own bones, nearest parent first.
            #[cfg(feature = "geometry")]
            {
                let geometries = set.resource.geometries();
                for (id, geometry) in geometries {
                    if let Some(chain) = inherited_by(geometry) {
                        found.push(Unprinted::new(
                            format!("what geometry {} inherits", id.as_str()),
                            chain,
                        ));
                    }
                }
            }
            // A jigsaw metadata file prints the length of its body: the bytes.
            #[cfg(feature = "jigsaw")]
            {
                let jigsaw = set.behavior.jigsaw();
                for (path, file) in &jigsaw.metadata {
                    found.push(Unprinted::new(
                        format!("the body of {path}"),
                        body_of(file).unwrap_or_default(),
                    ));
                }
            }
            // A structure prints of its layout only whether the file's tree is kept. The layout is
            // what makes the written file the read one (tag order, integer widths, the bytes after
            // the root tag): the bytes the structure is written as show all of it.
            #[cfg(feature = "structure")]
            {
                let structures = set.behavior.structures();
                for (path, file) in structures {
                    found.push(Unprinted::new(
                        format!("the bytes {path} is written as"),
                        bytes_of(file).unwrap_or_default(),
                    ));
                }
            }
            // A UI definition prints the name of the definition it inherits from: the flattened
            // definition, its own members over everything its chain hands on.
            #[cfg(feature = "json_ui")]
            {
                let ui = set.resource.ui();
                for control in ui.controls() {
                    // A definition without a base inherits nothing: its `Debug` is all of it.
                    if control.key.base.is_none() {
                        continue;
                    }
                    found.push(Unprinted::new(
                        format!(
                            "the body of the UI definition {}.{}",
                            control.namespace, control.key.name
                        ),
                        format!("{:?}", control.body()),
                    ));
                }
            }
            registries(set, &mut found);
            found
        }

        // The bytes of a jigsaw metadata body, which its `Debug` gives the length of.
        #[cfg(feature = "jigsaw")]
        #[allow(
            clippy::unnecessary_wraps,
            reason = "`files` takes readers that return `Option`"
        )]
        fn body_of(
            file: &Document<bedrock_addon::families::jigsaw::JigsawMetadata>,
        ) -> Option<String> {
            Some(file.value().body.escape_ascii().to_string())
        }

        // The bytes a structure is written as. Its `Debug` prints of the layout only whether the
        // file's tree is kept; the layout is what makes the written file the read one (tag order,
        // integer widths, the bytes after the root tag), so the written bytes show all of it.
        #[cfg(feature = "structure")]
        #[allow(
            clippy::unnecessary_wraps,
            reason = "`files` takes readers that return `Option`"
        )]
        fn bytes_of(
            file: &Document<bedrock_addon::families::structure::Structure>,
        ) -> Option<String> {
            Some(match file.value().to_bytes() {
                Ok(bytes) => bytes.escape_ascii().to_string(),
                Err(error) => format!("not written: {error:?}"),
            })
        }

        // What a geometry inherits, which its `Debug` gives as an identifier and two numbers: every
        // geometry of the chain with its own bones, nearest parent first. `None` for a geometry
        // without a parent (a layer that is not effective has none resolved).
        #[cfg(feature = "geometry")]
        fn inherited_by(
            geometry: &Document<bedrock_addon::families::geometry::Geometry>,
        ) -> Option<String> {
            let inherited = geometry.inherited.as_ref()?;
            let mut chain = String::new();
            for parent in inherited.chain() {
                writeln!(chain, "{}: {:?}", parent.identifier(), parent.bones())
                    .expect("a string takes any text");
            }
            Some(chain)
        }

        /// The part of a layer its `Debug` leaves out, for the types that have none.
        fn nothing<D>(_: &D) -> Option<String> {
            None
        }

        /// One slot of a table: its key, how many layers it has and whether the first is the
        /// effective one, then each layer by its full `Debug` (the pack and path are in its origin)
        /// and by `rest`, the part that `Debug` leaves out. With `first_is_printed` the first layer
        /// is not repeated: it is the entry the collection's own `Debug` prints under this key, and
        /// what that leaves out is a value of its own.
        fn slot<'a, D: Debug + 'a>(
            text: &mut String,
            key: &str,
            first_is_effective: bool,
            first_is_printed: bool,
            layers: impl Iterator<Item = &'a D>,
            rest: &dyn Fn(&D) -> Option<String>,
        ) {
            let layers: Vec<&D> = layers.collect();
            let first = if first_is_effective {
                "effective"
            } else {
                "not effective"
            };
            writeln!(text, "{key}: {} layers, the first {first}", layers.len())
                .expect("a string takes any text");
            for (position, layer) in layers
                .iter()
                .enumerate()
                .skip(usize::from(first_is_printed))
            {
                writeln!(text, "  {position}: {layer:?}").expect("a string takes any text");
                if let Some(rest) = rest(layer) {
                    writeln!(text, "  {position}, not in its Debug: {rest}")
                        .expect("a string takes any text");
                }
            }
        }

        /// The whole table of a registry: every identifier anything is kept of, in load order, with
        /// its layers (the effective document itself is in the registry's `Debug` and not repeated),
        /// each with `rest`; then the beta registry's table with every layer in full, its rejected
        /// files and its findings.
        fn registry<T>(
            at: &str,
            registry: &Registry<T>,
            rest: &dyn Fn(&Document<T>) -> Option<String>,
            found: &mut Vec<Unprinted>,
        ) where
            T: Definition + Debug,
            T::Beta: Debug,
        {
            let mut text = String::new();
            for (id, layers) in registry.all_layers() {
                let effective = registry.get(id).is_some();
                slot(
                    &mut text,
                    &format!("{id:?}"),
                    effective,
                    effective,
                    layers,
                    rest,
                );
            }
            if let Some(beta) = registry.beta() {
                for (id, layers) in beta.all_layers() {
                    let effective = beta.get(id).is_some();
                    slot(
                        &mut text,
                        &format!("beta {id:?}"),
                        effective,
                        false,
                        layers,
                        &nothing,
                    );
                }
                if !beta.rejected().is_empty() {
                    writeln!(text, "rejected by the beta registry: {:?}", beta.rejected())
                        .expect("a string takes any text");
                }
                let findings: Vec<_> = beta.diagnostics().collect();
                if !findings.is_empty() {
                    writeln!(text, "findings of the beta registry: {findings:?}")
                        .expect("a string takes any text");
                }
            }
            found.push(Unprinted::new(format!("{LAYERS}{at}"), text));
        }

        /// The whole table of a path map: every path a copy is kept of, with its layers, each with
        /// `rest`.
        fn files<T: Content + Debug>(
            at: &str,
            files: &Files<T>,
            rest: &dyn Fn(&Document<T>) -> Option<String>,
            found: &mut Vec<Unprinted>,
        ) {
            let mut text = String::new();
            for (path, layers) in files.all_layers() {
                let effective = files.get(path).is_some();
                slot(
                    &mut text,
                    &format!("{path}"),
                    effective,
                    effective,
                    layers,
                    rest,
                );
            }
            found.push(Unprinted::new(format!("{LAYERS}{at}"), text));
        }

        /// One value per registry and path map of both stacks, in accessor-list order, a group's
        /// members in the order of its fields.
        #[allow(clippy::too_many_lines, reason = "one line per registry and path map")]
        #[allow(
            clippy::ptr_arg,
            reason = "a build without a family has no registry to push"
        )]
        #[allow(
            unused_variables,
            reason = "a build without a family has no registry of a side"
        )]
        fn registries(set: &StackSet, found: &mut Vec<Unprinted>) {
            const B: &str = "of the behavior stack";
            const R: &str = "of the resource stack";
            let (b, r) = (&set.behavior, &set.resource);
            #[cfg(feature = "block_server")]
            {
                registry(
                    &format!("BlocksServer {B}"),
                    b.blocks_server(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "item")]
            {
                registry(&format!("Items {B}"), b.items(), &nothing, found);
            }
            #[cfg(feature = "entity_server")]
            {
                registry(
                    &format!("EntitiesServer {B}"),
                    b.entities_server(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "biome_server")]
            {
                registry(
                    &format!("BiomesServer {B}"),
                    b.biomes_server(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "spawn_rules")]
            {
                registry(&format!("SpawnRules {B}"), b.spawn_rules(), &nothing, found);
            }
            #[cfg(feature = "spawn_groups")]
            {
                registry(
                    &format!("SpawnGroups {B}"),
                    b.spawn_groups(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "feature")]
            {
                registry(&format!("Features {B}"), b.features(), &nothing, found);
            }
            #[cfg(feature = "jigsaw")]
            {
                let group = b.jigsaw();
                registry(
                    &format!("Jigsaw.structures {B}"),
                    &group.structures,
                    &nothing,
                    found,
                );
                registry(&format!("Jigsaw.pools {B}"), &group.pools, &nothing, found);
                registry(
                    &format!("Jigsaw.structure_sets {B}"),
                    &group.structure_sets,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Jigsaw.processors {B}"),
                    &group.processors,
                    &nothing,
                    found,
                );
                files(
                    &format!("Jigsaw.metadata {B}"),
                    &group.metadata,
                    &body_of,
                    found,
                );
            }
            #[cfg(feature = "recipe")]
            {
                let group = b.recipes();
                registry(
                    &format!("Recipes.crafting {B}"),
                    &group.crafting,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Recipes.furnace {B}"),
                    &group.furnace,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Recipes.brewing_mix {B}"),
                    &group.brewing_mix,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Recipes.brewing_container {B}"),
                    &group.brewing_container,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Recipes.material_reduction {B}"),
                    &group.material_reduction,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Recipes.smithing_transform {B}"),
                    &group.smithing_transform,
                    &nothing,
                    found,
                );
                registry(
                    &format!("Recipes.smithing_trim {B}"),
                    &group.smithing_trim,
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "animation")]
            {
                registry(&format!("Animations {B}"), b.animations(), &nothing, found);
            }
            #[cfg(feature = "animation")]
            {
                registry(
                    &format!("AnimationControllers {B}"),
                    b.animation_controllers(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "feature_rules")]
            {
                let group = b.feature_rules();
                registry(
                    &format!("FeatureRules.pregeneration_pass {B}"),
                    &group.pregeneration_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.first_pass {B}"),
                    &group.first_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.before_underground_pass {B}"),
                    &group.before_underground_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.underground_pass {B}"),
                    &group.underground_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.after_underground_pass {B}"),
                    &group.after_underground_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.before_surface_pass {B}"),
                    &group.before_surface_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.surface_pass {B}"),
                    &group.surface_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.after_surface_pass {B}"),
                    &group.after_surface_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.before_sky_pass {B}"),
                    &group.before_sky_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.sky_pass {B}"),
                    &group.sky_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.after_sky_pass {B}"),
                    &group.after_sky_pass,
                    &nothing,
                    found,
                );
                registry(
                    &format!("FeatureRules.final_pass {B}"),
                    &group.final_pass,
                    &nothing,
                    found,
                );
                // The registries of the passes the game does not define, inside the member's map.
                for (key, inside) in &group.unknown_passes {
                    registry(
                        &format!("FeatureRules.unknown_passes[{key}] {B}"),
                        inside,
                        &nothing,
                        found,
                    );
                }
            }
            #[cfg(feature = "dimension")]
            {
                registry(&format!("Dimensions {B}"), b.dimensions(), &nothing, found);
            }
            #[cfg(feature = "poi")]
            {
                let group = b.poi();
                registry(&format!("Poi.types {B}"), &group.types, &nothing, found);
                registry(&format!("Poi.tags {B}"), &group.tags, &nothing, found);
            }
            #[cfg(feature = "dialogue")]
            {
                registry(&format!("Dialogue {B}"), b.dialogue(), &nothing, found);
            }
            #[cfg(feature = "trade")]
            {
                files(
                    &format!("TradeTables {B}"),
                    b.trade_tables(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "structure")]
            {
                files(&format!("Structures {B}"), b.structures(), &bytes_of, found);
            }
            #[cfg(feature = "loot")]
            {
                files(&format!("LootTables {B}"), b.loot_tables(), &nothing, found);
            }
            #[cfg(feature = "function")]
            {
                registry(&format!("Functions {B}"), b.functions(), &nothing, found);
            }
            #[cfg(feature = "behavior_tree")]
            {
                registry(
                    &format!("BehaviorTrees {B}"),
                    b.behavior_trees(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "voxel_shape")]
            {
                registry(
                    &format!("VoxelShapes {B}"),
                    b.voxel_shapes(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "camera")]
            {
                let group = b.cameras();
                registry(
                    &format!("Cameras.presets {B}"),
                    &group.presets,
                    &nothing,
                    found,
                );
                registry(&format!("Cameras.lists {B}"), &group.lists, &nothing, found);
            }
            #[cfg(feature = "aim_assist")]
            {
                let group = b.aim_assist();
                registry(
                    &format!("AimAssist.presets {B}"),
                    &group.presets,
                    &nothing,
                    found,
                );
                registry(
                    &format!("AimAssist.categories {B}"),
                    &group.categories,
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "sound_definitions_server")]
            {
                registry(
                    &format!("SoundDefinitionsServer {B}"),
                    b.sound_definitions_server(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "shifts")]
            {
                registry(&format!("Shifts {B}"), b.shifts(), &nothing, found);
            }
            #[cfg(feature = "biome_client")]
            {
                registry(
                    &format!("BiomesClient {R}"),
                    r.biomes_client(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "animation")]
            {
                registry(&format!("Animations {R}"), r.animations(), &nothing, found);
            }
            #[cfg(feature = "animation_controller")]
            {
                registry(
                    &format!("AnimationControllers {R}"),
                    r.animation_controllers(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "geometry")]
            {
                registry(
                    &format!("Geometries {R}"),
                    r.geometries(),
                    &inherited_by,
                    found,
                );
            }
            #[cfg(feature = "deferred_settings")]
            {
                let group = r.deferred_settings();
                registry(
                    &format!("DeferredSettings.lighting {R}"),
                    &group.lighting,
                    &nothing,
                    found,
                );
                registry(
                    &format!("DeferredSettings.atmosphere {R}"),
                    &group.atmosphere,
                    &nothing,
                    found,
                );
                registry(
                    &format!("DeferredSettings.water {R}"),
                    &group.water,
                    &nothing,
                    found,
                );
                registry(
                    &format!("DeferredSettings.color_grading {R}"),
                    &group.color_grading,
                    &nothing,
                    found,
                );
                registry(
                    &format!("DeferredSettings.cubemaps {R}"),
                    &group.cubemaps,
                    &nothing,
                    found,
                );
                files(
                    &format!("DeferredSettings.shadows {R}"),
                    &group.shadows,
                    &nothing,
                    found,
                );
                files(
                    &format!("DeferredSettings.pbr_fallback {R}"),
                    &group.pbr_fallback,
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "block_client")]
            {
                registry(
                    &format!("BlocksClient {R}"),
                    r.blocks_client(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "block_culling")]
            {
                registry(
                    &format!("BlockCulling {R}"),
                    r.block_culling(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "ddui")]
            {
                let group = r.data_driven_ui();
                registry(
                    &format!("DataDrivenUi.roots {R}"),
                    &group.roots,
                    &nothing,
                    found,
                );
                registry(
                    &format!("DataDrivenUi.compositions {R}"),
                    &group.compositions,
                    &nothing,
                    found,
                );
                registry(
                    &format!("DataDrivenUi.styles {R}"),
                    &group.styles,
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "texture_ui_info")]
            {
                files(
                    &format!("TextureUiInfos {R}"),
                    r.texture_ui_infos(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "render_controller")]
            {
                registry(
                    &format!("RenderControllers {R}"),
                    r.render_controllers(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "fog")]
            {
                registry(&format!("Fogs {R}"), r.fogs(), &nothing, found);
            }
            #[cfg(feature = "entity_client")]
            {
                registry(
                    &format!("EntitiesClient {R}"),
                    r.entities_client(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "entity_client_atomic")]
            {
                registry(
                    &format!("EntitiesClientAtomic {R}"),
                    r.entities_client_atomic(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "attachable")]
            {
                registry(
                    &format!("Attachables {R}"),
                    r.attachables(),
                    &nothing,
                    found,
                );
            }
            #[cfg(feature = "particle")]
            {
                registry(&format!("Particles {R}"), r.particles(), &nothing, found);
            }
        }
    };
}
