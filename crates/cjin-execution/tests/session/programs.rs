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
fn an_unannounced_child_keeps_its_test_result() {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    let mut trace = report();
    trace.unseen.push("/opt/tool/bin/helper (NotInjected)".into());
    let result = run(Path::new("."), trace, &[], Default::default(), |eval, cmd| {
        cmd.rows.push(eval.now(WT, "Cargo.toml"));
    });
    assert!(matches!(&result, Ok(run) if run.outcome == "pass"), "{result:?}");
    let line = cjin_runner::take_tracer_fault_line().unwrap();
    assert!(line.contains("p:test") && line.contains("/opt/tool/bin/helper (NotInjected)"), "{line}");
}
