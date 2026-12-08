use super::scratch_repo::Scratch;

/// Write a pytest stand-in whose version can be recorded and matched, and return its absolute run words.
pub(super) fn fake_pytest(repo: &Scratch) -> Vec<String> {
    let (path, script) = if cfg!(windows) {
        ("tools/pytest.cmd", "@echo off\r\nif \"%1\"==\"--version\" (echo pytest 9.1.1) else (echo 1 passed in 0.03s)\r\n")
    } else {
        ("tools/pytest", "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then\n    echo 'pytest 9.1.1'\nelse\n    echo '1 passed in 0.03s'\nfi\n")
    };
    repo.write(path, script);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(repo.0.join(path), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    vec![repo.0.join(path).to_str().unwrap().to_owned()]
}
