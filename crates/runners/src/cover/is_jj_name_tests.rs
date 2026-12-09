use super::is_jj_name::is_jj_name;

#[test]
fn is_jj_name_matches_dot_jj_alone() {
    let rows = [
        (".jj", true),
        ("jj", false),
        (".jjx", false),
        ("x.jj", false),
        (".JJ", false),
        (".git", false),
        ("", false),
    ];
    for (name, expected) in rows {
        assert_eq!(is_jj_name(name), expected, "row {name:?}");
    }
}
