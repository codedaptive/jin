// codechi:test zit
use super::build_env;

#[test]
fn a_build_does_not_set_system_tools() {
    assert!(build_env().iter().all(|(name, _)| name != "JIN_SYSTEM_TOOLS"));
}
