// codechi:test zit
use crate::fill_slot::fill_slot;
use cjin_ting::TingError;
use std::process::{Child, Command, Stdio};

#[test]
fn fill_slot_keeps_a_running_child_and_refills_an_exited_one() {
    for row in ["running child", "exited child", "empty slot"] {
        match row {
            "running child" => {
                let child = Command::new("sleep")
                    .arg("30")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap();
                let id = child.id();
                let mut slot = Some(child);
                let mut called = false;
                let answer = fill_slot(&mut slot, || {
                    called = true;
                    Err(TingError::NotFound)
                });
                let slot_id = slot.as_ref().map(Child::id);
                if let Some(mut child) = slot.take() {
                    child.kill().unwrap();
                    child.wait().unwrap();
                }
                assert_eq!(answer, Ok(false), "{row}");
                assert!(!called, "{row}");
                assert_eq!(slot_id, Some(id), "{row}");
            }
            "exited child" => {
                let mut child = Command::new("true")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap();
                child.wait().unwrap();
                let mut slot = Some(child);
                let answer = fill_slot(&mut slot, || Err(TingError::NotFound));
                assert_eq!(answer, Err(TingError::NotFound), "{row}");
                assert!(slot.is_none(), "{row}");
            }
            "empty slot" => {
                let mut slot = None;
                let mut started_id = None;
                let answer = fill_slot(&mut slot, || {
                    let child = Command::new("true")
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn()
                        .map_err(|error| TingError::Other(error.to_string()))?;
                    started_id = Some(child.id());
                    Ok(child)
                });
                assert_eq!(answer, Ok(true), "{row}");
                assert!(started_id.is_some(), "{row}");
                assert_eq!(slot.as_ref().map(Child::id), started_id, "{row}");
                let mut child = slot.take().unwrap();
                assert!(child.wait().unwrap().success(), "{row}");
            }
            _ => unreachable!(),
        }
    }
}
