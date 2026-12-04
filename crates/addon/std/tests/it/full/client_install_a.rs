//! The full-stack smoke over the first client install: the load, the link pass and the writer, and the
//! default world. `full` says how the trees are loaded and run.

mod load {
    load_tests!(CLIENT_INSTALL_A);
}

mod link {
    link_tests!(CLIENT_INSTALL_A);
}

mod write {
    write_tests!(CLIENT_INSTALL_A);
}

mod default_world {
    default_world_test!(CLIENT_INSTALL_A, pinned);
}
