//! The component table: one row per key, and the metadata each row carries.

use bedrock_addon_core::versioning::ComponentTable;
use bedrock_addon_family_entity_server::component::EntityComponent;

fn table() -> &'static ComponentTable<bedrock_addon_family_entity_server::Entity> {
    EntityComponent::TABLE
}

#[test]
fn the_component_table_is_sorted_and_namespaced() {
    let rows = table().0;
    assert!(table().is_sorted(), "rows are sorted by name, each once");
    assert!(rows.iter().all(|row| row.name.starts_with("minecraft:")));
}

#[test]
fn the_component_table_rows_carry_their_versions_and_requirements() {
    let get = |name: &str| table().get(name).expect(name);
    let v = |s: &str| {
        let mut parts = s.split('.').map(|n| n.parse::<u16>().unwrap());
        let mut next = || parts.next().unwrap();
        bedrock_addon_core::version::FormatVersion::new(next(), next(), next())
    };
    assert_eq!(
        get("minecraft:block_climber").supersedes,
        Some("minecraft:scaffolding_climber")
    );
    assert_eq!(get("minecraft:block_climber").released, Some(v("1.17.10")));
    assert_eq!(get("minecraft:apply_knockback_rules").released, None);
    assert!(get("minecraft:apply_knockback_rules").requires.is_empty());
    assert_eq!(
        get("minecraft:behavior.enderman_take_block").deprecated_since,
        Some(v("1.21.100"))
    );
    // `owner_launch_immunity_ticks` is no member.
    assert_eq!(get("minecraft:projectile").fields.len(), 3);
    assert_eq!(get("minecraft:health").released, Some(v("1.8.0")));
}
