use super::current_platform;

#[test]
fn this_machine_is_named_by_its_os_first() {
    assert!(current_platform().starts_with(&format!("{}-", std::env::consts::OS)));
}
