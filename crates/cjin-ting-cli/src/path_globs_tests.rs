// codechi:test zut
use crate::path_globs;

#[test]
fn groups_paths_into_globs() {
    let x = "x".repeat(20_000);
    let y = "y".repeat(20_000);
    for (case, paths, expected) in [
        ("empty", vec![], vec![]),
        ("short", vec!["a".into(), "b".into()], vec!["/{a,a/**,b,b/**}".to_owned()]),
        (
            "over 64 KiB",
            vec![x.clone(), y.clone()],
            vec![format!("/{{{x},{x}/**}}"), format!("/{{{y},{y}/**}}")],
        ),
    ] {
        assert_eq!(path_globs(&paths), expected, "{case}");
    }
}
