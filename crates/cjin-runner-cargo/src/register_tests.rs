use super::*;

#[cfg(unix)]
#[test]
fn register_learns_a_candidate_reached_through_a_read_link_and_keeps_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let target = top.join("target/debug/tool");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, "candidate").unwrap();
    let link = top.join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let found = register_beside_an_output(&top, &link, WT, |artifacts| {
        artifacts.candidates.insert(target, "p/bin/tool".into());
    });
    assert!(found.result.is_ok());
    assert!(found.refusal.is_none(), "{:?}", found.refusal);
    assert_eq!(found.learned, BTreeSet::from(["p/bin/tool".into()]));
    assert_eq!(found.reads, BTreeSet::from([link]));
    assert!(found.built.is_empty());
}

#[cfg(unix)]
#[test]
fn register_refuses_a_link_to_an_unattributed_target_as_a_direct_read() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let target = top.join("target/debug/notes");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, "not an output").unwrap();
    let link = top.join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let found = register_beside_an_output(&top, &link, WT, |_| {});
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains("Cargo did not attribute"), "{refusal}");
    assert!(refusal.contains(&format!("{} (reaches {})", link.display(), target.display())), "{refusal}");
    assert_eq!(found.reads, BTreeSet::from([link]));
    assert!(found.learned.is_empty());
}
