//! The world of a trade table: one behaviour pack with the table file, linked.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use crate::link::common::stacks;

pub const FILE: &str = "trading/demo_trades.json";

/// A table of one trade that wants `wants` and gives `gives` (JSON arrays).
pub fn trades(wants: &str, gives: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.30", "tiers": [{{"total_exp_required": 0, "groups": [{{"trades": [{{"wants": {wants}, "gives": {gives}}}]}}]}}]}}"#
    )
}

pub fn linked(
    behavior: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> bedrock_addon::diagnostic::Diagnostics {
    let set = stacks(behavior, &[], load);
    assert_eq!(
        set.behavior.trade_tables().iter().count(),
        1,
        "{:#?}",
        set.behavior
            .trade_tables()
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    set.link_with(&options)
}
