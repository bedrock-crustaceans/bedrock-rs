//! The docs.rs build of every published package. Cargo cannot inherit `[package.metadata]` from
//! the workspace, so each manifest carries the same table, and these tests hold every member to
//! it: all features on, `--cfg docsrs` for rustdoc, and a library root that turns on `doc_cfg`
//! under it, which badges each item with the features it needs.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    /// The `[package.metadata.docs.rs]` table every published package has.
    const DOCS_RS: &str = "all-features = true\nrustdoc-args = [\"--cfg\", \"docsrs\"]\n";

    /// The inner attribute every published library root has.
    const DOC_CFG: &str = "#![cfg_attr(docsrs, feature(doc_cfg))]";

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf()
    }

    fn table(path: &Path) -> toml::Table {
        toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    /// The directory of every member, its `dir/*` globs expanded as cargo does.
    fn members() -> Vec<PathBuf> {
        let root = workspace_root();
        let workspace = table(&root.join("Cargo.toml"));
        let members = workspace["workspace"]["members"].as_array().unwrap();
        let mut dirs = Vec::new();
        for member in members {
            let member = member.as_str().unwrap();
            if let Some(parent) = member.strip_suffix("/*") {
                for entry in fs::read_dir(root.join(parent)).unwrap() {
                    let dir = entry.unwrap().path();
                    if dir.join("Cargo.toml").is_file() {
                        dirs.push(dir);
                    }
                }
            } else {
                dirs.push(root.join(member));
            }
        }
        dirs.sort();
        dirs
    }

    /// The members whose manifest does not say `publish = false`.
    fn published() -> Vec<(PathBuf, toml::Table)> {
        members()
            .into_iter()
            .map(|dir| {
                let manifest = table(&dir.join("Cargo.toml"));
                (dir, manifest)
            })
            .filter(|(_, manifest)| {
                manifest["package"].get("publish") != Some(&toml::Value::Boolean(false))
            })
            .collect()
    }

    fn relative(dir: &Path) -> String {
        dir.strip_prefix(workspace_root())
            .unwrap()
            .display()
            .to_string()
    }

    #[test]
    fn every_published_package_builds_its_docs_with_every_feature() {
        let expected: toml::Table = toml::from_str(DOCS_RS).unwrap();
        let wrong: Vec<String> = published()
            .iter()
            .filter(|(_, manifest)| {
                let docs_rs = manifest["package"]
                    .get("metadata")
                    .and_then(|metadata| metadata.get("docs"))
                    .and_then(|docs| docs.get("rs"))
                    .and_then(toml::Value::as_table);
                docs_rs != Some(&expected)
            })
            .map(|(dir, _)| relative(dir))
            .collect();
        assert!(
            wrong.is_empty(),
            "these manifests lack the [package.metadata.docs.rs] table\n{DOCS_RS}: {wrong:#?}"
        );
    }

    #[test]
    fn every_published_library_root_turns_on_doc_cfg_for_docs_rs() {
        let wrong: Vec<String> = published()
            .iter()
            .map(|(dir, _)| dir.join("src/lib.rs"))
            .filter(|lib| lib.is_file())
            .filter(|lib| {
                let text = fs::read_to_string(lib).unwrap();
                !text.lines().any(|line| line == DOC_CFG)
            })
            .map(|lib| relative(&lib))
            .collect();
        assert!(
            wrong.is_empty(),
            "these library roots lack `{DOC_CFG}`: {wrong:#?}"
        );
    }

    #[test]
    fn xtask_and_the_test_helpers_are_not_published() {
        let published: Vec<String> = published().iter().map(|(dir, _)| relative(dir)).collect();
        for private in ["xtask", "crates/addon/test_support"] {
            assert!(
                !published.contains(&private.to_owned()),
                "{private} is published"
            );
        }
    }
}
