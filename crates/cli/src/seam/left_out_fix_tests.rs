use super::left_out_fix::left_out_fix;

// (case, left-out paths, tracked paths, jj, ccwuji, cone, folder it ran in, expected fix)
type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str], bool, bool, bool, &'a str, &'a str);

#[test]
fn left_out_fix_names_the_folders_own_tool() {
    let rows: &[Row] = &[
        ("jj one", &["a"], &[], true, false, true, "", "jj sparse set --add=a"),
        ("jj three", &["a", "b", "c"], &[], true, false, true, "", "jj sparse set --add=a --add=b --add=c"),
        ("jj wins one", &["a"], &[], true, true, true, "", "jj sparse set --add=a"),
        ("jj wins three", &["a", "b", "c"], &[], true, true, true, "", "jj sparse set --add=a --add=b --add=c"),
        ("ccwuji one", &["a"], &[], false, true, true, "", "ccwuji need a"),
        ("ccwuji three", &["a", "b", "c"], &[], false, true, true, "", "ccwuji need a; ccwuji need b; ccwuji need c"),
        ("git one", &["a"], &[], false, false, true, "", "git sparse-checkout add a"),
        ("git three", &["a", "b", "c"], &[], false, false, true, "", "git sparse-checkout add a b c"),
        ("git from sub", &["a"], &[], false, false, true, "sub", "git sparse-checkout add ../a"),
        ("jj from sub", &["a"], &[], true, false, true, "sub", "jj sparse set --add=a"),
        ("ccwuji from sub", &["a"], &[], false, true, true, "sub", "ccwuji need a"),
        ("jj non-cone from sub", &["out"], &[], true, false, false, "a/b", "jj sparse set --add=out"),
        ("ccwuji non-cone from sub", &["out"], &[], false, true, false, "a/b", "ccwuji need out"),
        ("git non-cone at top", &["out"], &[], false, false, false, "", "git sparse-checkout add /out"),
        (
            "git non-cone from a/b",
            &["out", "lib/x.rs"],
            &[],
            false,
            false,
            false,
            "a/b",
            "git -C ../.. sparse-checkout add /out lib/x.rs",
        ),
        ("git non-cone from in", &["out"], &[], false, false, false, "in", "git -C .. sparse-checkout add /out"),
        ("star", &["o*t"], &[], false, false, false, "", r"git sparse-checkout add '/o\*t'"),
        ("question", &["a?b"], &[], false, false, false, "", r"git sparse-checkout add '/a\?b'"),
        ("bracket", &["x[1]"], &[], false, false, false, "", r"git sparse-checkout add '/x\[1]'"),
        ("backslash", &[r"back\slash"], &[], false, false, false, "", r"git sparse-checkout add '/back\\slash'"),
        (
            "leading bang", &["!bang/jin.toml"],
            &[], false, false, false, "", r"git sparse-checkout add '\!bang/jin.toml'"
        ),
        ("leading hash", &["#h/jin.toml"], &[], false, false, false, "", r"git sparse-checkout add '\#h/jin.toml'"),
        ("anchored bang", &["!bang"], &[], false, false, false, "", "git sparse-checkout add '/!bang'"),
        ("nested bang", &["a/!b"], &[], false, false, false, "", "git sparse-checkout add 'a/!b'"),
        ("trailing space", &["trail "], &[], false, false, false, "", r"git sparse-checkout add '/trail\ '"),
        ("trailing spaces", &["trail  "], &[], false, false, false, "", r"git sparse-checkout add '/trail\ \ '"),
        ("quoted quote", &["it's[1]"], &[], false, false, false, "", r"git sparse-checkout add '/it'\''s\[1]'"),
        ("lone quote", &["it's"], &[], false, false, false, "", r"git sparse-checkout add '/it'\''s'"),
        ("jj space", &["a b"], &[], true, false, true, "", "jj sparse set '--add=a b'"),
        ("ccwuji quote", &["it's"], &[], false, true, true, "", r"ccwuji need 'it'\''s'"),
        ("cone space from sub", &["x y"], &[], false, false, true, "sub", "git sparse-checkout add '../x y'"),
        ("cone dash at top", &["-x"], &[], false, false, true, "", "git sparse-checkout add ./-x"),
        ("cone space at top", &["a b"], &[], false, false, true, "", "git sparse-checkout add 'a b'"),
        ("non-cone space at top", &["a b"], &[], false, false, false, "", "git sparse-checkout add '/a b'"),
        ("ccwuji dash", &["-x"], &[], false, true, true, "", "ccwuji need -x"),
        ("ccwuji option", &["--json"], &[], false, true, true, "", "ccwuji need -- --json"),
        (
            "ccwuji option and path", &["--key/a", "b"], &[], false, true, true, "",
            "ccwuji need -- --key/a; ccwuji need b",
        ),
        ("jj dash", &["-x"], &[], true, false, true, "", "jj sparse set --add=-x"),
        ("non-cone dash nested", &["-y/f"], &[], false, false, false, "", "git sparse-checkout add /-y/f"),
        ("non-cone mid space", &["a b/c"], &[], false, false, false, "", "git sparse-checkout add 'a b/c'"),
        (
            "mixed from a/b", &["lib/x.rs", "o*t"], &[], false, false, false, "a/b",
            r"git -C ../.. sparse-checkout add lib/x.rs '/o\*t'",
        ),
        ("file", &["lib/a.rs"], &["lib/a.rs", "lib/b.rs"], false, false, true, "", "git sparse-checkout add lib"),
        (
            "two files", &["lib/a.rs", "lib/b.rs"], &["lib/a.rs", "lib/b.rs", "lib/c.rs"],
            false, false, true, "", "git sparse-checkout add lib",
        ),
        ("folder", &["out"], &["out/x"], false, false, true, "", "git sparse-checkout add out"),
        (
            "star file", &["st*r/f"], &["st*r/f", "st*r/g"], false, false, true, "",
            "git sparse-checkout add --skip-checks 'st*r'",
        ),
        (
            "bracket file", &["x[1]/f"], &["x[1]/f"], false, false, true, "",
            "git sparse-checkout add --skip-checks 'x[1]'",
        ),
        (
            "backslash file", &[r"b\s/f"], &[r"b\s/f"], false, false, true, "",
            r"git sparse-checkout add --skip-checks 'b\s'",
        ),
        ("dash file", &["-d/f"], &["-d/f"], false, false, true, "", "git sparse-checkout add ./-d"),
        (
            "top files", &["a.txt", "b.txt"], &["a.txt", "b.txt"], false, false, true, "",
            "git sparse-checkout reapply",
        ),
        (
            "top files from sub", &["a.txt", "b.txt"], &["a.txt", "b.txt"], false, false, true, "sub",
            "git sparse-checkout reapply",
        ),
        (
            "top file and folder", &["a.txt", "lib/b"], &["a.txt", "lib/b"], false, false, true, "",
            "git sparse-checkout add lib",
        ),
        (
            "nested folders", &["out/x", "b", "out"], &[], false, false, true, "",
            "git sparse-checkout add b out",
        ),
        (
            "nested file", &["out", "out/x/f"], &["out/x/f"], false, false, true, "",
            "git sparse-checkout add out",
        ),
        (
            "first appearance", &["lib/a", "x/y", "lib/b"], &["lib/a", "x/y", "lib/b"],
            false, false, true, "", "git sparse-checkout add lib x",
        ),
        (
            "file from sub", &["lib/a.rs"], &["lib/a.rs"], false, false, true, "sub",
            "git sparse-checkout add ../lib",
        ),
        (
            "star and plain", &["st*r/f", "lib/a"], &["st*r/f", "lib/a"], false, false, true, "",
            "git sparse-checkout add --skip-checks 'st*r' lib",
        ),
        ("jj tracked", &["lib/a"], &["lib/a"], true, false, true, "", "jj sparse set --add=lib/a"),
        ("ccwuji tracked", &["lib/a"], &["lib/a"], false, true, true, "", "ccwuji need lib/a"),
        (
            "non-cone tracked", &["lib/a"], &["lib/a"], false, false, false, "",
            "git sparse-checkout add lib/a",
        ),
    ];
    let mut failures = Vec::new();
    for (name, paths, tracked, jj, wuji, cone, ran_in, expected) in rows {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let tracked: Vec<String> = tracked.iter().map(|path| path.to_string()).collect();
        let got = left_out_fix(&paths, &tracked, *jj, *wuji, *cone, ran_in);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
