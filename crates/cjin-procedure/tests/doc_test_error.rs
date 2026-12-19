// codechi:test rit
mod stand_ins;
use stand_ins::{ran, Repo};

const TEST: &str = "rs:a/doc/a::src/governor.rs - Governor (line 13)";

fn repo_with_doc_test() -> Repo {
    let mut repo = Repo::new();
    repo.inline.insert(TEST.into(), "a/src/governor.rs".into());
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/src/governor.rs".into(), "1".into());
    }
    repo.outcomes.insert(TEST.into(), "error".into());
    repo.reasons.insert(TEST.into(), "Cargo build failed: openssl-sys build script failed".into());
    repo.compiled.insert(TEST.into(), vec!["a/src/governor.rs".into(), "b/src.py".into()]);
    repo
}

#[test]
fn stored_doc_test_error_does_not_answer_after_a_build_input_changes() {
    for (label, file, state) in [
        ("own source", "a/src/governor.rs", "3"),
        ("built from another zone", "b/src.py", "2"),
    ] {
        let mut repo = repo_with_doc_test();
        repo.edit("a/src/governor.rs", "2");
        let (first, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: first prove failed: {:?}", proved.err());
        assert!(ran(&first).contains(&TEST.to_string()), "{label}: doc test did not run: {}", first.text());
        assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == "error"),
            "{label}: doc test did not store an error: {}", first.text());

        repo.edit(file, state);
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: second prove failed: {:?}", proved.err());
        assert!(!report.answered.iter().any(|(case, _)| case.id == TEST),
            "{label}: answered from the stored error after a build input changed: {}", report.text());
        assert!(ran(&report).contains(&TEST.to_string()), "{label}: doc test did not run again: {}", report.text());
        println!("{label}: passed");
    }
}
