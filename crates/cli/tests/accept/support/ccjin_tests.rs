use super::{ccjin, World};

#[test]
#[ignore = "acceptance: make accept"]
fn ccjin_in_a_bare_folder_returns_with_a_code() {
    let w = World::new();
    let ran = ccjin(&w, &w.root, &[]);
    assert!(ran.code.is_some(), "{}", ran.shown());
}
