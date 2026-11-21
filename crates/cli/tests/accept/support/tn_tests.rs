use super::{tn, World};

#[test]
#[ignore = "acceptance: make accept"]
fn tn_in_a_bare_folder_returns_with_a_code() {
    let w = World::new();
    let ran = tn(&w, &w.root, &[]);
    assert!(ran.code.is_some(), "{}", ran.shown());
}
