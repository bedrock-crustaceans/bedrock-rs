//! The script bundle (`bedrock_addon_family_script::ScriptBundle`): a pack's script files read
//! outside a stack, the normaliser of import specifiers against the observed table, the
//! syntax check and the findings. `bedrock_addon`'s tests load the fixture packs through a
//! stack.

use bedrock_addon_core::test_cost as cost;

mod common;

mod normalize;

mod parse;

mod rules;

mod syntax;
