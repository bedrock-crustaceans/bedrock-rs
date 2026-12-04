//! The full-stack smoke over the Bedrock Dedicated Server install: the load, the link pass and
//! the writer, the default world, and the load on a small stack. `full` says how the trees are
//! loaded and run.

mod load {
    load_tests!(SERVER_INSTALL);
}

mod link {
    link_tests!(SERVER_INSTALL);
}

mod write {
    write_tests!(SERVER_INSTALL);
}

mod default_world {
    default_world_test!(SERVER_INSTALL, pinned);
}

#[test]
fn the_server_install_loads_and_links_on_a_thread_with_one_mebibyte_of_stack() {
    super::support::check_on_a_small_stack(super::support::SERVER_INSTALL, 1024 * 1024);
}
