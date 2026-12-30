use crate::WatchAliases;
use std::path::PathBuf;

#[test]
fn names_keep_direct_and_overlapping_routes_without_crossing_another_link() {
    let aliases = WatchAliases::default();
    let pairs = [
        ("/repo/a", "/outside"), ("/repo/b", "/outside"), ("/repo/c", "/outside/sub"),
        ("/repo/a/inner", "/nested"), ("/repo/b/inner", "/nested"),
    ].map(|(name, target)| (name.into(), target.into()));
    aliases.publish(pairs.into(), &|| true);
    for (reported, expected) in [
        ("/outside/sub/x", vec!["/outside/sub/x", "/repo/c/x", "/repo/a/sub/x", "/repo/b/sub/x"]),
        ("/outside/inner/x", vec!["/outside/inner/x"]),
        ("/nested", vec!["/nested", "/repo/a/inner", "/repo/b/inner"]),
        ("/nested/x", vec!["/nested/x", "/repo/a/inner/x", "/repo/b/inner/x"]),
        ("/outside-other/x", vec!["/outside-other/x"]),
    ] {
        let expected: Vec<_> = expected.into_iter().map(PathBuf::from).collect();
        assert_eq!(aliases.names(reported.into()), expected, "{reported}");
    }
}
