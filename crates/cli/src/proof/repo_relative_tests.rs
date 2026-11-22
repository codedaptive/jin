use std::path::Path;

use super::repo_relative;

#[test]
fn repo_relative_names_a_path_under_top_with_slashes_and_others_as_given() {
    let rows = [
        ("under top", "/repo/tensile.toml", "tensile.toml"),
        (
            "nested",
            "/repo/validation/tensile/unit/0123456789abcdef.json",
            "validation/tensile/unit/0123456789abcdef.json",
        ),
        ("not under top", "/elsewhere/x.json", "/elsewhere/x.json"),
    ];
    for (name, path, expected) in rows {
        assert_eq!(repo_relative(Path::new("/repo"), Path::new(path)), expected, "{name}");
    }
}
