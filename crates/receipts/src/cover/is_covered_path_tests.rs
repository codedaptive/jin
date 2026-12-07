use super::{is_covered_path, CoverRules};

#[test]
fn coverage_depends_on_the_path_and_rules() {
    let rules = CoverRules { ignore: vec!["*.log".into()], also: vec!["keep".into()] };
    for (path, expected) in [
        ("src/a.rs", true),
        ("build/out.log", false),
        ("keep/out.log", true),
        ("src/jin.toml", false),
        ("validation/jin/unit/x.json", false),
        (".jin/index.json", false),
    ] {
        assert_eq!(is_covered_path(path, &rules), expected, "{path}");
    }
}
