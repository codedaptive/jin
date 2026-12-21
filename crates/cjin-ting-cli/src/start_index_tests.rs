// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;

#[test]
fn missing_index_program_returns_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path());
    assert!(matches!(ting.start_index(), Err(TingError::NotFound)));
}
