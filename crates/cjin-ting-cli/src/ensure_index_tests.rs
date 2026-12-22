// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;
use std::process::{Command, Stdio};

#[test]
fn ensure_index_keeps_a_running_child_and_clears_an_exited_one_on_start_failure() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path());
    for (program, args) in [("sleep", vec!["30"]), ("true", vec![])] {
        let mut command = Command::new(program);
        command.args(args).current_dir(dir.path())
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let (mut child, family) = cjin_runner::held_spawn(&mut command).unwrap();
        let id = child.id();
        if program == "true" {
            child.wait().unwrap();
        }
        let mut slot = Some((child, family));
        let answer = ting.ensure_index(&mut slot);
        if program == "sleep" {
            assert_eq!(slot.as_ref().map(|(child, _)| child.id()), Some(id));
            let (mut running, mut family) = slot.unwrap();
            family.stop(&mut running);
            assert!(matches!(answer, Ok(false)), "{answer:?}");
        } else {
            assert!(matches!(answer, Err(TingError::NotFound)), "{answer:?}");
            assert!(slot.is_none());
        }
    }
}
