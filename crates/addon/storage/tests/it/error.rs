//! The storage error.

use bedrock_addon_storage::{PackPath, PathRejected, StorageError};

#[test]
fn path_rejected_carries_the_written_path_and_core_reason() {
    let reason = PackPath::new("../escape.json").unwrap_err();
    let error = StorageError::PathRejected {
        path: "../escape.json".into(),
        reason,
    };
    assert!(matches!(
        error,
        StorageError::PathRejected {
            reason: PathRejected::DotSegment { index: 0 },
            ..
        }
    ));
}
