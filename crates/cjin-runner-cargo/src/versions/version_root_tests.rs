// codechi:test zut
use super::*;

#[test]
fn version_key() {
    let built = |root: &str| -> Result<Home, RunFault> {
        Ok(Home::Built { root: root.into(), workspace: std::path::PathBuf::from("/w"), id: "member 0.1.0".into() })
    };
    for (name, owner, home, expected) in [
        ("listed root", "crates/a", Ok(Home::Root), "crates/a"),
        ("built by another root", "tools/member", built("tools"), "tools"),
        ("built by the top", "member", built(""), "."),
        ("listed top", "", Ok(Home::Root), "."),
        ("unknown home", "crates/b", Ok(Home::Unknown), "crates/b"),
        ("home not answered", "crates/c", Err(RunFault::Failed("cargo metadata failed".into())), "crates/c"),
    ] {
        assert_eq!(super::version_key(owner, &home), expected, "{name}");
    }
}
