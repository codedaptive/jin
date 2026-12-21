use std::process::Command;

pub(crate) fn rerun_with_cargo(test: &str) -> bool {
    if std::env::var_os("CARGO").is_some_and(|cargo| cargo == env!("CARGO")) { return false; }
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", test])
        .env("CARGO", env!("CARGO")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
    true
}
