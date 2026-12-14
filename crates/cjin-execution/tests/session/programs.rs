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
