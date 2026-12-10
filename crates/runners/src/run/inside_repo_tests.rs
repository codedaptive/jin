use std::path::Path;
use super::inside_repo::inside_repo;

#[test]
fn inside_repo_cases() {
    let cases: &[(&str, &str, &str, &[&str], bool)] = &[
        ("bare", "sccache", "/repo/sub", &["/repo"], false),
        ("dot relative", "./tools/run.sh", "/repo/sub", &["/repo"], true),
        ("relative", "scripts/x.sh", "/repo/sub", &["/repo"], true),
        ("escapes", "../shared/x", "/repo", &["/repo"], false),
        ("back inside", "../sub/x", "/repo/sub", &["/repo"], true),
        ("outside", "/opt/homebrew/bin/sccache", "/repo/sub", &["/repo"], false),
        ("dot", "/repo/./tools/sccache", "/repo/sub", &["/repo"], true),
        ("parent", "/repo/../etc/x", "/repo/sub", &["/repo"], false),
        ("component boundary", "/repository/x", "/repo/sub", &["/repo"], false),
        ("second root", "/private/repo/x", "/repo/sub", &["/repo", "/private/repo"], true),
    ];
    let mut failures = Vec::new();
    for (label, program, cwd, roots, expected) in cases {
        let roots: Vec<&Path> = roots.iter().map(Path::new).collect();
        let actual = inside_repo(program, Path::new(cwd), &roots);
        if actual != *expected { failures.push(format!("{label}: expected {expected}, got {actual}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
