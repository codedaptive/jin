use super::repository_name;

#[test]
fn repository_name_is_the_top_folders_last_component() {
    let rows = [("/work/zeta", "zeta"), ("/other/alpha/", "alpha"), ("zeta", "zeta"), ("/", "/")];
    for (top, expected) in rows {
        assert_eq!(repository_name(top), expected, "top {top:?}");
    }
}
