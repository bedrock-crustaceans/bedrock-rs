//! The script side of a manifest (`bedrock_addon_family_script::ScriptModule`): stage 1 reads
//! it, discovery makes a plugin of it and resolution gives the plugin its modules. Each fixture
//! row is a pack folder that mirrors a BDS 1.26.36.1 probe run, resolved against
//! `catalog_bds_1_26_36.toml`.

mod catalog;

mod common;

mod parse;

mod rules;

mod versions;
