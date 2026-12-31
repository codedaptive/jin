use super::old_startup_runner;

#[test]
fn names_the_runner_of_an_old_startup_key_only() {
    let mut failed = Vec::new();
    for (name, expected) in [
        ("py:startup", Some("py")),
        ("cargo:startup", Some("cargo")),
        ("swift:startup", Some("swift")),
        ("py:other:startup", Some("py:other")),
        ("build:startup", None),
        ("build:cargo:startup", None),
        ("startup:startup", None),
        ("startup:py", None),
        ("startup:py:startup", None),
        (":startup", None),
        ("startup", None),
        ("py:startup:more", None),
        ("py", None),
        ("", None),
    ] {
        let actual = old_startup_runner(name);
        if actual != expected {
            failed.push(format!("{name:?}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
