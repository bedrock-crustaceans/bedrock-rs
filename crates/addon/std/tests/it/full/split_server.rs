//! The full-stack smoke over the server half of the split client pack tree: the load, the link pass and the writer, and the
//! default world. `full` says how the trees are loaded and run.

mod load {
    load_tests!(SPLIT_SERVER);
}

mod link {
    link_tests!(SPLIT_SERVER);
}

mod write {
    write_tests!(SPLIT_SERVER);
}

mod default_world {
    default_world_test!(SPLIT_SERVER, pinned);
}
