use super::left_out_fix::left_out_fix;

#[test]
fn left_out_fix_names_the_folders_own_tool() {
    let rows: &[(&str, &[&str], bool, bool, &str)] = &[
        ("jj one", &["a"], true, false, "jj sparse set --add a"),
        ("jj three", &["a", "b", "c"], true, false, "jj sparse set --add a --add b --add c"),
        ("jj wins one", &["a"], true, true, "jj sparse set --add a"),
        ("jj wins three", &["a", "b", "c"], true, true, "jj sparse set --add a --add b --add c"),
        ("ccwuji one", &["a"], false, true, "ccwuji need a"),
        ("ccwuji three", &["a", "b", "c"], false, true, "ccwuji need a; ccwuji need b; ccwuji need c"),
        ("git one", &["a"], false, false, "git sparse-checkout add a"),
        ("git three", &["a", "b", "c"], false, false, "git sparse-checkout add a b c"),
    ];
    let mut failures = Vec::new();
    for (name, paths, jj, wuji, expected) in rows {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let got = left_out_fix(&paths, *jj, *wuji);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
