// codechi:test zit

#[cfg(unix)]
#[test]
fn init_never_names_an_unreadable_product_file_it_never_read() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let jin = format!(
        "levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'py'\nkind = 'pytest'\nprogram = {}\nroots = ['sample']\n",
        serde_json::to_string(&crate::interpreter::interpreter()).unwrap()
    );
    let repo = crate::throwaway_repo::throwaway_repo(&[
        ("jin.toml", &jin),
        ("sample/__init__.py", ""),
        ("sample/lib.py", "def one():\n    \"\"\"\n    >>> one()\n    1\n    \"\"\"\n    return 1\n\n\ndef test_one_inline():\n    assert one() == 1\n"),
        ("sample/test_a.py", "def test_two():\n    assert 1 + 1 == 2\n"),
    ]);
    let top = repo.path();
    let ting = crate::scratch_ting::ScratchTing::new();
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");

    let product_file = top.join("sample/lib.py");
    fs::set_permissions(&product_file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&product_file).is_ok() {
        fs::set_permissions(&product_file, fs::Permissions::from_mode(0o600)).unwrap();
        eprintln!("skipped: mode 000 does not stop this process reading (root)");
        return;
    }
    let out = crate::init_command::init_command(top, &ting).output();
    fs::set_permissions(&product_file, fs::Permissions::from_mode(0o600)).unwrap();
    let out = out.unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.lines().any(|line| line.contains("sample/lib.py") && line.contains("unreadable")), "{out:?}");
}
