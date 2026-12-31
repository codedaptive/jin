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
    tracer_fake::settle(tmp.path(), None);
    let (result, _) = run(tmp.path(), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert!(result.rows.contains(&Row::new(cjin_rows::PROGRAM, path.to_string_lossy(), format!("{hash}+x"))));
}

#[test]
fn an_unannounced_child_keeps_the_result_and_observed_inputs() {
    let mut trace = report();
    trace.unseen.push("/opt/tool/bin/helper (NotInjected)".into());
    let (result, faults) = run(Path::new("."), trace, &["Cargo.toml"], Default::default(), |eval, cmd| {
        cmd.rows.push(eval.now(WT, "Cargo.toml"));
    }).unwrap();
    assert_eq!(result.outcome, "pass");
    assert!(!result.group.iter().any(|(_, _, rows)| rows.iter().any(|r| r.kind == WT && r.name == "Cargo.toml")));
    let [message] = faults.as_slice() else { panic!("{faults:?}") };
    assert!(message.contains("helper (NotInjected)") && message.contains("did not announce"));
    assert!(result.rows.iter().any(|r| r.name == "Cargo.toml" && r.kind == WT));
}
