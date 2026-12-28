// codechi:test zit

#[cfg(unix)]
#[test]
fn init_never_names_an_unreadable_product_file_it_never_read() {
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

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
    let held = tempfile::tempdir().unwrap();
    let aside = held.path().join("lib.py");
    fs::rename(&product_file, &aside).unwrap();
    let fifo = std::ffi::CString::new(product_file.as_os_str().as_bytes()).unwrap();
    // SAFETY: fifo is a valid NUL-terminated pathname and the mode is valid.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    assert!(fs::symlink_metadata(&product_file).unwrap().file_type().is_fifo());
    let out = crate::init_command::init_command(top, &ting).output();
    fs::rename(&aside, &product_file).unwrap();
    let out = out.unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stdout.lines().chain(stderr.lines()).any(|line| line.contains("sample/lib.py") && line.contains("unreadable")), "{out:?}");
}
