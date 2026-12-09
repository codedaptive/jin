use std::path::Path;

use super::is_jj_path::is_jj_path;

#[test]
fn is_jj_path_matches_a_last_name_of_dot_jj() {
    let rows = [
        ("ws/.jj", true),
        (".jj", true),
        ("../ws/.jj", true),
        ("ws/.jj/working_copy", false),
        ("ws/x.jj", false),
        ("ws", false),
        ("", false),
        ("..", false),
    ];
    for (path, expected) in rows {
        assert_eq!(is_jj_path(Path::new(path)), expected, "row {path:?}");
    }
}
