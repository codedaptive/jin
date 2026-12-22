// codechi:test zut
use crate::kept_fds::kept_fds;
use std::process::Command;

#[test]
fn kept_fds_uses_the_child_environment() {
    let make = ("MAKEFLAGS", Some("-j8 --jobserver-auth=7,4"));
    let cargo = ("CARGO_MAKEFLAGS", Some("-j8 --jobserver-auth=5,7"));
    let removed = ("MAKEFLAGS", None);
    for (label, changes, inherits, expected) in [
        ("override", vec![make], true, vec![4, 7]),
        ("cargo", vec![cargo], false, vec![5, 7]),
        ("env_removed", vec![removed], true, vec![]),
        ("inherit", vec![], true, vec![8, 9]),
        ("isolated", vec![], false, vec![]),
        ("closed", vec![("MAKEFLAGS", Some("--jobserver-auth=4,6"))], false, vec![4]),
        ("shared", vec![make, cargo], false, vec![4, 5, 7]),
    ] {
        let mut command = Command::new("sh");
        for (name, value) in changes {
            match value {
                Some(flags) => command.env(name, flags),
                None => command.env_remove(name),
            };
        }
        let actual = kept_fds(
            &command,
            inherits,
            |name| (name == "MAKEFLAGS").then(|| "--jobserver-auth=8,9".into()),
            |fd| fd != 6,
        );
        assert_eq!(actual, expected, "{label}");
    }
}
