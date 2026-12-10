use super::left_out_fix::left_out_fix;

// (case, left-out paths, jj, ccwuji, cone, folder it ran in, expected fix)
type Row<'a> = (&'a str, &'a [&'a str], bool, bool, bool, &'a str, &'a str);

#[test]
fn left_out_fix_names_the_folders_own_tool() {
    let rows: &[Row] = &[
        ("jj one", &["a"], true, false, true, "", "jj sparse set --add a"),
        ("jj three", &["a", "b", "c"], true, false, true, "", "jj sparse set --add a --add b --add c"),
        ("jj wins one", &["a"], true, true, true, "", "jj sparse set --add a"),
        ("jj wins three", &["a", "b", "c"], true, true, true, "", "jj sparse set --add a --add b --add c"),
        ("ccwuji one", &["a"], false, true, true, "", "ccwuji need a"),
        ("ccwuji three", &["a", "b", "c"], false, true, true, "", "ccwuji need a; ccwuji need b; ccwuji need c"),
        ("git one", &["a"], false, false, true, "", "git sparse-checkout add a"),
        ("git three", &["a", "b", "c"], false, false, true, "", "git sparse-checkout add a b c"),
        ("git from sub", &["a"], false, false, true, "sub", "git sparse-checkout add ../a"),
        ("jj from sub", &["a"], true, false, true, "sub", "jj sparse set --add a"),
        ("ccwuji from sub", &["a"], false, true, true, "sub", "ccwuji need a"),
        ("jj non-cone from sub", &["out"], true, false, false, "a/b", "jj sparse set --add out"),
        ("ccwuji non-cone from sub", &["out"], false, true, false, "a/b", "ccwuji need out"),
        ("git non-cone at top", &["out"], false, false, false, "", "git sparse-checkout add /out"),
        (
            "git non-cone from a/b",
            &["out", "lib/x.rs"],
            false,
            false,
            false,
            "a/b",
            "git -C ../.. sparse-checkout add /out lib/x.rs",
        ),
        ("git non-cone from in", &["out"], false, false, false, "in", "git -C .. sparse-checkout add /out"),
    ];
    let mut failures = Vec::new();
    for (name, paths, jj, wuji, cone, ran_in, expected) in rows {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let got = left_out_fix(&paths, *jj, *wuji, *cone, ran_in);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
