use super::needs_build::needs_build;

#[test]
fn needs_build_names_the_roots_and_the_next_step() {
    let said = needs_build("crates/a, crates/b");
    assert!(said.contains("crates/a, crates/b"), "{said}");
    assert!(said.contains("Next: cjin prove"), "{said}");
}
