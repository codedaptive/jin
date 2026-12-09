use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

use checks::{Check, Cover, Kind};

use super::run_cargo_home;

/// One row: the case, the check's own `CARGO_HOME`, the inherited variables, the cargo home.
type Row = (&'static str, Option<&'static str>, &'static [(&'static str, &'static str)], &'static str);

#[test]
fn run_cargo_home_is_the_checks_else_the_inherited_else_the_homes_dot_cargo() {
    let rows: [Row; 8] = [
        ("the check's own wins", Some("/check/cargo"), &[("CARGO_HOME", "/jin/cargo"), ("HOME", "/home/me")],
            "/check/cargo"),
        ("an empty own is unset", Some(""), &[("CARGO_HOME", "/jin/cargo")], "/jin/cargo"),
        ("the inherited CARGO_HOME", None, &[("CARGO_HOME", "/jin/cargo"), ("HOME", "/home/me")], "/jin/cargo"),
        ("an empty inherited is unset", None, &[("CARGO_HOME", ""), ("HOME", "/home/me")], "/home/me/.cargo"),
        ("HOME's .cargo", None, &[("HOME", "/home/me"), ("USERPROFILE", "/users/me")], "/home/me/.cargo"),
        ("an empty HOME is unset", None, &[("HOME", ""), ("USERPROFILE", "/users/me")], "/users/me/.cargo"),
        ("USERPROFILE's .cargo", None, &[("USERPROFILE", "/users/me")], "/users/me/.cargo"),
        ("no home at all", None, &[], ".cargo"),
    ];
    for (case, own, inherited, want) in rows {
        let mut check = Check::new("c".into(), "jin.toml".into(), vec!["cargo".into()], Kind::Test, Cover::Repository);
        if let Some(own) = own {
            check.env.insert("CARGO_HOME".into(), own.into());
        }
        let vars: BTreeMap<&str, &str> = inherited.iter().copied().collect();
        let var = |name: &str| vars.get(name).map(OsString::from);
        // Compared as paths, by component, so `/home/me\.cargo` on Windows matches the literal.
        assert_eq!(PathBuf::from(run_cargo_home(&check, &var)), PathBuf::from(want), "{case}");
    }
}
