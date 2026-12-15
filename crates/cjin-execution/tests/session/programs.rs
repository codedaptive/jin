// codechi:test rit
use super::*;

#[test]
fn registration_uses_the_verified_program_hash_even_after_replacement() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("tool");
    let mut trace = report();
    let hash = cjin_rows::program_hash(b"original");
    trace.programs.insert(path.clone(), hash.clone());
    std::fs::write(&path, b"replacement").unwrap();
    let result = run(tmp.path(), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert!(result.rows.contains(&Row::new(cjin_rows::PROGRAM, path.to_string_lossy(), format!("{hash}+x"))));
}

#[test]
fn an_unannounced_child_holds_its_test_on_the_observed_inputs() {
    let mut trace = report();
    trace.unseen.push("/Applications/Xcode-beta.app/usr/bin/xcodebuild (NotInjected)".into());
    let error = run(Path::new("."), trace, &[], Default::default(), |eval, cmd| {
        cmd.rows.push(eval.now(WT, "Cargo.toml"));
    }).unwrap_err();
    let RunError::Pending { message, retry_on_change: Some(rows), tracer_fault: false, tree_changed: false, .. } = error
        else { panic!("{error:?}") };
    assert!(message.contains("xcodebuild (NotInjected)") && message.contains("did not announce"));
    assert!(rows.iter().any(|r| r.name == "Cargo.toml" && r.kind == WT));
}
