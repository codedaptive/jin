use super::left_out_type::LeftOut;

#[test]
fn left_out_holds_path_or_under_it() {
    let rows: [(&str, &[&str], &str, bool); 6] = [
        ("nothing held", &[], "a", false),
        ("exact path held", &["a"], "a", true),
        ("a file under the path held", &["a/b"], "a", true),
        ("a sibling sharing a prefix", &["ab"], "a", false),
        ("a deeper path held", &["a/b/c"], "a/b", true),
        ("the parent held but not the child", &["a"], "a/b", false),
    ];
    for (name, held, path, expected) in rows {
        let left = LeftOut { held: held.iter().map(|h| (*h).to_owned()).collect(), ..LeftOut::default() };
        assert_eq!(left.holds(path), expected, "row {name}");
    }
}
