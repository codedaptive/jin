use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

use checks::{Check, Cover, Kind};

use super::run_cargo_home::run_cargo_home;

/// One row: the case, the check's own `CARGO_HOME`, the inherited variables, the cargo home (`None`: none found).
type Row = (&'static str, Option<&'static str>, &'static [(&'static str, &'static str)], Option<&'static str>);

#[test]
fn run_cargo_home_is_the_checks_else_the_inherited_else_the_homes_dot_cargo_else_none() {
    let rows: [Row; 8] = [
        ("the check's own wins", Some("/check/cargo"), &[("CARGO_HOME", "/jin/cargo"), ("HOME", "/home/me")],
            Some("/check/cargo")),
        ("an empty own is unset", Some(""), &[("CARGO_HOME", "/jin/cargo")], Some("/jin/cargo")),
        ("the inherited CARGO_HOME", None, &[("CARGO_HOME", "/jin/cargo"), ("HOME", "/home/me")], Some("/jin/cargo")),
        ("an empty inherited is unset", None, &[("CARGO_HOME", ""), ("HOME", "/home/me")], Some("/home/me/.cargo")),
        ("HOME's .cargo", None, &[("HOME", "/home/me"), ("USERPROFILE", "/users/me")], Some("/home/me/.cargo")),
        ("an empty HOME is unset", None, &[("HOME", ""), ("USERPROFILE", "/users/me")], Some("/users/me/.cargo")),
        ("USERPROFILE's .cargo", None, &[("USERPROFILE", "/users/me")], Some("/users/me/.cargo")),
        ("no home at all", None, &[], None),
    ];
    for (case, own, inherited, want) in rows {
        let mut check = Check::new("c".into(), "jin.toml".into(), vec!["cargo".into()], Kind::Test, Cover::Repository);
        if let Some(own) = own {
            check.env.insert("CARGO_HOME".into(), own.into());
        }
        let vars: BTreeMap<&str, &str> = inherited.iter().copied().collect();
        let var = |name: &str| vars.get(name).map(OsString::from);
        // Compared as paths, by component, so `/home/me\.cargo` on Windows matches the literal.
        assert_eq!(run_cargo_home(&check, &var).map(PathBuf::from), want.map(PathBuf::from), "{case}");
    }
}
