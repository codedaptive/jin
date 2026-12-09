use std::path::Path;

use super::is_jj_path::is_jj_path;

#[test]
fn is_jj_path_matches_dot_jj_below_the_root_or_on_an_outside_path() {
    let rows = [
        ("ws/.jj", "", true),
        (".jj", "", true),
        ("../ws/.jj", "", true),
        ("ws/.jj/working_copy", "", true),
        ("ws/x.jj", "", false),
        ("ws", "", false),
        ("", "", false),
        ("..", "", false),
        ("ws/.jj/../x", "", false),
        ("/r/.jj/repo/x", "/r/.jj/repo", false),
        ("/r/.jj/repo/../ws/x", "/r/.jj/repo", true),
        ("/r/.jj/repo", "/r/.jj/repo", false),
        ("/r/.jj/repo/../../.jj/x", "/r/.jj/repo", true),
        ("/elsewhere/x", "/r/.jj/repo", false),
        ("/a/repo/../ws/x", "/a/repo", false),
        ("/r/.jj/repo/../ws/.jj/w", "/r/.jj/repo", true),
        ("/a/repo/../ws/.jj/working_copy", "/a/repo", true),
        ("/a/repo/./sub/.jj", "/a/repo", true),
    ];
    for (full, root, expected) in rows {
        assert_eq!(is_jj_path(Path::new(full), Path::new(root)), expected, "row {full:?} under {root:?}");
    }
}
