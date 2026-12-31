// codechi:test zit
#[test]
fn a_verbatim_input_with_current_and_parent_folders_is_named_from_the_top() {
    let repo = crate::throwaway_repo::throwaway_repo(&[("jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/store']\n[[zone]]\nname = 'store'\npaths = ['crates/store']\n")]);
    let top = repo.path().canonicalize().unwrap();
    let path = format!(r"{}\crates\.\gone\..\store\receipts.rs", top.display());
    let binary = std::process::Command::new(env!("CARGO_BIN_EXE_cjin"));
    let out = crate::cjin_under_test::cjin_under_test(&binary)
        .current_dir(repo.path())
        .env_remove("CJIN_CONFIG")
        .args(["new-test", &path, "--level", "zut", "--print"])
        .output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(text.lines().next(), Some("crates/store/receipts.rs"), "{text}");
    assert!(text.contains("line:      // codechi:test zut"), "{text}");
    assert!(!repo.path().join("crates/store/receipts.rs").exists());
}
