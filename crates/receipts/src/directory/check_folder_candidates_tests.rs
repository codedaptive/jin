use super::check_folder_candidates;

#[test]
fn check_folder_candidates_are_repo_relative_with_forward_slashes() {
    let rows: [(&str, &[&str]); 2] = [
        ("unit", &["validation/jin/unit"]),
        ("cargo test", &["validation/jin/cargo-test-0031fd18feb55b6b", "validation/jin/cargo test"]),
    ];
    for (id, want) in rows {
        let candidates = check_folder_candidates(id);
        assert_eq!(candidates, want, "{id:?}");
        assert!(candidates.iter().all(|candidate| !candidate.contains('\\')), "{id:?}: {candidates:?}");
    }
}
