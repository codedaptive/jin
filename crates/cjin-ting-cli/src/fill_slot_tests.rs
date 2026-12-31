// codechi:test zit
use crate::fill_slot::fill_slot;
use cjin_ting::TingError;
use std::process::{Command, Stdio};

#[test]
fn fill_slot_keeps_a_running_child_fills_an_empty_slot_and_a_failed_start_leaves_it_empty() {
    for row in ["running child", "exited child", "empty slot"] {
        match row {
            "running child" => {
                let mut command = Command::new("sleep");
                command.arg("30").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                let (child, family) = cjin_runner::held_spawn(&mut command).unwrap();
                let id = child.id();
                let mut slot = Some((child, family));
                let mut called = false;
                let answer = fill_slot(&mut slot, || {
                    called = true;
                    Err(TingError::NotFound)
                });
                let slot_id = slot.as_ref().map(|(child, _)| child.id());
                if let Some((mut child, mut family)) = slot.take() {
                    family.stop(&mut child);
                }
                assert_eq!(answer, Ok(false), "{row}");
                assert!(!called, "{row}");
                assert_eq!(slot_id, Some(id), "{row}");
            }
            "exited child" => {
                let mut command = Command::new("true");
                command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                let (mut child, family) = cjin_runner::held_spawn(&mut command).unwrap();
                child.wait().unwrap();
                let mut slot = Some((child, family));
                let answer = fill_slot(&mut slot, || Err(TingError::NotFound));
                assert_eq!(answer, Err(TingError::NotFound), "{row}");
                assert!(slot.is_none(), "{row}");
            }
            "empty slot" => {
                let mut slot = None;
                let mut started_id = None;
                let answer = fill_slot(&mut slot, || {
                    let mut command = Command::new("true");
                    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                    let (child, family) = cjin_runner::held_spawn(&mut command)
                        .map_err(|error| TingError::Other(error.to_string()))?;
                    started_id = Some(child.id());
                    Ok((child, family))
                });
                assert_eq!(answer, Ok(true), "{row}");
                assert!(started_id.is_some(), "{row}");
                assert_eq!(slot.as_ref().map(|(child, _)| child.id()), started_id, "{row}");
                let (mut child, _family) = slot.take().unwrap();
                assert!(child.wait().unwrap().success(), "{row}");
            }
            _ => unreachable!(),
        }
    }
}
