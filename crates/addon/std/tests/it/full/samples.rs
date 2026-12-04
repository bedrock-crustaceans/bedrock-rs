//! The full-stack smoke over the sample packs: the load, the link pass and the writer. `full` says how the trees are loaded and run.

mod load {
    load_tests!(SAMPLES);
}

mod link {
    link_tests!(SAMPLES);
}

mod write {
    write_tests!(SAMPLES);
}
