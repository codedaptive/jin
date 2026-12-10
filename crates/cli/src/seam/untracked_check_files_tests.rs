use super::untracked_check_files::untracked_check_files;

#[test]
fn untracked_check_files_keeps_the_top_and_the_folder_asked() {
    let rows: &[(&str, &[&str], &str, &[&str])] = &[
        ("top only", &["jin.toml"], "sub", &["jin.toml"]),
        ("under asked", &["sub/jin.toml", "sub/deep/jin.toml"], "sub", &["sub/deep/jin.toml", "sub/jin.toml"]),
        ("sibling not kept", &["other/jin.toml"], "sub", &[]),
        ("prefix trap", &["subway/jin.toml", "sub/jin.toml"], "sub", &["sub/jin.toml"]),
        (
            "asked empty keeps all",
            &["b/jin.toml", "jin.toml", "a/c/jin.toml"],
            "",
            &["a/c/jin.toml", "b/jin.toml", "jin.toml"],
        ),
        (
            "non-check files dropped",
            &["sub/jin.tomlx", "sub/Jin.toml", "notes.txt", "sub/x/jin.toml"],
            "sub",
            &["sub/x/jin.toml"],
        ),
        ("sorted, each once", &["sub/jin.toml", "jin.toml", "sub/jin.toml"], "sub", &["jin.toml", "sub/jin.toml"]),
    ];
    let mut failures = Vec::new();
    for (name, untracked, asked, want) in rows {
        let untracked: Vec<String> = untracked.iter().map(|p| p.to_string()).collect();
        let got = untracked_check_files(&untracked, asked);
        if got != *want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
