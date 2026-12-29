use cjin_rows::old_startup_runner;

#[test]
fn only_a_runner_followed_by_startup_is_an_old_startup_group() {
    for (owner, expected) in [
        ("cargo:startup", Some("cargo")),
        ("my-runner:startup", Some("my-runner")),
        ("build:startup", None),
        ("startup:startup", None),
        ("build:cargo:startup", None),
        ("cargo:root:startup", Some("cargo:root")),
        ("startup:cargo", None),
        (":startup", None),
        ("startup", None),
    ] {
        assert_eq!(old_startup_runner(owner), expected, "{owner}");
    }
}
