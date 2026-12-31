#[cfg(not(windows))]
#[test]
fn told_on_stop_returns_the_result_without_creating_a_marker() {
    use super::told_on_stop::told_on_stop;

    let marker = std::env::temp_dir().join(format!("cjin-pytest-{}.told", std::process::id()));
    assert_eq!(told_on_stop(&marker, || 7), 7);
    assert!(!marker.exists());
}
