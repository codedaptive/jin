// codechi:test zut
use super::State;

#[test]
fn version_order_ignores_tool_order_and_version_numbers() {
    let mut state = State::default();
    let mut tools = [("rustc".into(), "9".into()), ("cargo".into(), "2".into())];
    let first = state.version("cargo", "a", &tools).unwrap().1;
    tools[0].1 = "1".into();
    assert!(state.version("cargo", "a", &tools).unwrap().1 > first);
    tools[0].1 = "9".into();
    tools.reverse();
    assert_eq!(state.version("cargo", "a", &tools), Some((("cargo".into(), "a".into()), first)));
    assert_eq!(state.version("cargo", "a", &[]), None);
    let other = state.version("cargo", "b", &tools).unwrap().1;
    assert_ne!(other, first);
    assert_eq!(state.version("cargo", "b", &tools), Some((("cargo".into(), "b".into()), other)));
}
