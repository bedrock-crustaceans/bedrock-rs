//! The command version a tick entry carries, from the `min_engine_version` of the pack whose
//! tick list names it, and the queue order it gives.

use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_family_function::{QueueOrder, TickFunction};

use crate::common::tick_list;

#[test]
fn the_queue_order_follows_the_listing_pack_s_command_version() {
    // p0 (1.18.10) lists `a`, p1 (1.18.0) lists `b`.
    let p0 = tick_list("tick_queue_order", "p0");
    let p1 = tick_list("tick_queue_order", "p1");
    assert_eq!(
        p1.values,
        [TickFunction {
            function: FunctionPath::parse("b"),
            command_version: 17,
        }]
    );
    assert_eq!(
        p0.values,
        [TickFunction {
            function: FunctionPath::parse("a"),
            command_version: 18,
        }]
    );
    assert_eq!(p1.values[0].queue_order(), QueueOrder::NextToExecute);
    assert_eq!(p0.values[0].queue_order(), QueueOrder::AfterCaller);
}

#[test]
fn the_queue_order_changes_at_command_version_18() {
    assert_eq!(
        QueueOrder::from_command_version(17),
        QueueOrder::NextToExecute
    );
    assert_eq!(
        QueueOrder::from_command_version(18),
        QueueOrder::AfterCaller
    );
    assert_eq!(
        QueueOrder::from_command_version(8),
        QueueOrder::NextToExecute
    );
    assert_eq!(
        QueueOrder::from_command_version(46),
        QueueOrder::AfterCaller
    );
}

#[test]
fn a_tick_list_of_a_pack_without_a_min_engine_version_is_command_version_46() {
    let tick = tick_list("tick_without_min_engine_version", "p0");
    assert_eq!(
        tick.values,
        [TickFunction {
            function: FunctionPath::parse("a"),
            command_version: 46,
        }]
    );
    assert_eq!(tick.values[0].queue_order(), QueueOrder::AfterCaller);
}
