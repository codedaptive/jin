// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;

#[test]
fn missing_program_returns_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let cases = [
        (dir.path().join("absent-ccting"), "sync"),
        (dir.path().join("absent-ccting"), "index"),
        ("jin-no-such-ccting-7f3a".into(), "sync"),
        ("jin-no-such-ccting-7f3a".into(), "index"),
    ];
    for (program, verb) in cases {
        assert!(
            matches!(CliTing::new(&program, dir.path()).start_verb(verb), Err(TingError::NotFound)),
            "{program:?} {verb}"
        );
    }
}
