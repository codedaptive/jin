use super::*;

#[test]
fn register_refuses_a_direct_staged_copy_read() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let staging = cjin_runner::RunFolder::make(&top, "staging-").unwrap();
    let copy = staging.path().join("tool");
    std::fs::write(&copy, "staged").unwrap();
    let found = register_configured(&top, &copy, WT, &[], &[], &[], false, Some(staging), false, |_| {});
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains("Cargo did not attribute"), "{refusal}");
    assert!(refusal.contains(&copy.display().to_string()), "{refusal}");
    assert!(found.reads.is_empty());
}

#[cfg(unix)]
#[test]
fn register_refuses_a_link_to_a_staged_copy_and_keeps_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let staging = cjin_runner::RunFolder::make(&top, "staging-").unwrap();
    let copy = staging.path().join("tool");
    std::fs::write(&copy, "staged").unwrap();
    let link = top.join("link");
    std::os::unix::fs::symlink(&copy, &link).unwrap();
    let found = register_configured(&top, &link, WT, &[], &[], &[], false, Some(staging), false, |_| {});
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains("Cargo did not attribute"), "{refusal}");
    assert!(refusal.contains(&format!("{} (reaches {})", link.display(), copy.display())), "{refusal}");
    assert_eq!(found.reads, BTreeSet::from([link]));
}

#[cfg(unix)]
#[test]
fn register_does_not_refuse_a_staged_link_that_is_build_output() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let staging = cjin_runner::RunFolder::make(&top, "staging-").unwrap();
    let copy = staging.path().join("tool");
    std::fs::write(&copy, "staged").unwrap();
    let link = top.join("link");
    std::os::unix::fs::symlink(&copy, &link).unwrap();
    let found = register_configured(&top, &link, WT, &[], std::slice::from_ref(&link), &[], false, Some(staging), false, |_| {});
    assert!(found.result.is_ok());
    assert!(found.refusal.is_none(), "{:?}", found.refusal);
    assert!(found.learned.is_empty());
}

#[test]
fn register_recognizes_cargo_bookkeeping_for_a_direct_output_directory() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let target = top.join("target/debug");
    std::fs::create_dir_all(&target).unwrap();
    let found = register_configured(&top, &target, WT, &[], &[], &[], false, None, true, |_| {});
    assert!(found.result.is_ok());
    assert!(found.refusal.is_none(), "{:?}", found.refusal);
    assert!(found.reads.is_empty());
}

#[cfg(unix)]
#[test]
fn register_recognizes_cargo_bookkeeping_through_a_link_to_an_output_directory() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let target = top.join("target/debug");
    std::fs::create_dir_all(&target).unwrap();
    let link = top.join("target/search-link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let found = register_configured(&top, &link, WT, &[], &[], &[], false, None, true, |_| {});
    assert!(found.result.is_ok());
    assert!(found.refusal.is_none(), "{:?}", found.refusal);
    assert_eq!(found.reads, BTreeSet::from([link]));
}
