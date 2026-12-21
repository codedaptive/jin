// codechi:test zit
use super::build_env;

#[test]
fn a_build_sets_the_system_tools_star_on_macos() {
    let markers: Vec<_> = build_env(None).into_iter().filter(|(name, _)| name == "JIN_SYSTEM_TOOLS")
        .map(|(_, value)| value).collect();
    if cfg!(target_os = "macos") {
        assert_eq!(markers, ["*"]);
    } else {
        assert!(markers.is_empty(), "{markers:?}");
    }
}
