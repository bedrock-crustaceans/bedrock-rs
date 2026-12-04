//! Geometry files generated from a fixed seed: a xorshift generator and the files older than
//! 1.12.0 it builds.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

/// A xorshift generator: the same files on every run.
pub struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number below `n`.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// One time in `n`.
    pub fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }

    pub fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[usize::try_from(self.below(of.len() as u64)).unwrap()]
    }
}

/// `, "<name>": <value>` one time in `n`, the value picked from `values`.
fn member(r: &mut Random, n: u64, name: &str, values: &[&str]) -> String {
    if r.one_in(n) {
        format!(r#", "{name}": {}"#, r.pick(values))
    } else {
        String::new()
    }
}

/// A file older than 1.12.0 over a grid of its members: locators as a vector or an
/// object with and without `rotation`, cubes with and without members, every side-car member
/// present or not, in every version range (and without a version).
pub fn legacy_file(r: &mut Random) -> String {
    let version = r.pick(&[
        "",
        r#""format_version": "1.0.0", "#,
        r#""format_version": "1.1.0", "#,
        r#""format_version": "1.7.0", "#,
        r#""format_version": "1.8.0", "#,
        r#""format_version": "1.10.0", "#,
        r#""format_version": "1.11.0", "#,
    ]);
    let mut geometries = Vec::new();
    for g in 0..=r.below(3) {
        let parent = if r.one_in(4) { ":geometry.parent" } else { "" };
        let mut bones = Vec::new();
        for b in 0..r.below(3) {
            let mut cubes = Vec::new();
            for _ in 0..r.below(3) {
                cubes.push(
                    format!(
                        r#"{{"n": 0{}{}{}{}}}"#,
                        member(r, 2, "origin", &["[0, 0, 0]", "[-4, 12, -2]"]),
                        member(r, 2, "size", &["[1, 1, 1]", "[8, 12, 5]"]),
                        member(r, 3, "uv", &["[0, 0]", "[16.5, 16]"]),
                        member(r, 4, "mirror", &["true", r#""true""#, r#""maybe""#]),
                    )
                    .replace(r#""n": 0, "#, "")
                    .replace(r#""n": 0"#, ""),
                );
            }
            let mut locators = Vec::new();
            for l in 0..r.below(3) {
                locators.push(format!(
                    r#""l{l}": {}"#,
                    r.pick(&[
                        "[1, 2, 3]",
                        r#"{"offset": [0, 1, 0]}"#,
                        r#"{"offset": [0, 1, 0], "rotation": [0, 90, 0]}"#,
                        r#"{"offset": [0, 1, 0], "ignore_inherited_scale": true}"#,
                        r#"{"offset": [0, 1, 0], "rotation": [1, 2, 3], "ignore_inherited_scale": false}"#,
                    ])
                ));
            }
            let cubes = if r.one_in(3) {
                String::new()
            } else {
                format!(r#", "cubes": [{}]"#, cubes.join(", "))
            };
            let locators = if r.one_in(2) {
                String::new()
            } else {
                format!(r#", "locators": {{{}}}"#, locators.join(", "))
            };
            bones.push(format!(
                r#"{{"name": "b{b}"{}{}{}{}{}{}{}{}{cubes}{locators}}}"#,
                member(r, 5, "reset", &["true", "false", r#""true""#]),
                member(r, 5, "neverRender", &["true", "false"]),
                member(r, 5, "mirror", &["true", r#""true""#, r#""no""#]),
                member(r, 6, "parent", &[r#""b0""#, r#""ghost""#]),
                member(r, 6, "bind_pose_rotation", &["[0, 90, 0]"]),
                member(r, 3, "pivot", &["[0, 24, 0]"]),
                member(r, 8, "poly_mesh", &[r#"{"polys": "tri_list"}"#]),
                member(r, 8, "texture_meshes", &[r#"[{"texture": "t"}]"#]),
            ));
        }
        let bones = if r.one_in(4) {
            String::new()
        } else {
            format!(r#", "bones": [{}]"#, bones.join(", "))
        };
        geometries.push(
            format!(
                r#""geometry.g{g}{parent}": {{"n": 0{}{}{}{}{}{bones}}}"#,
                member(r, 3, "texturewidth", &["64", "128"]),
                member(r, 4, "visible_bounds_width", &["2", "0", "1.5"]),
                member(r, 5, "preserve_model_pose", &["true", "false"]),
                member(r, 6, "debug", &["true"]),
                member(r, 10, "cape", &[r#""geometry.cape""#]),
            )
            .replace(r#""n": 0, "#, "")
            .replace(r#""n": 0"#, ""),
        );
    }
    format!("{{{version}{}}}", geometries.join(", "))
}
