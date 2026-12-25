// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;

#[test]
fn ensure_index_keeps_a_running_child_clears_an_exited_one_and_starts_only_one_index() {
    let dir = tempfile::tempdir().unwrap();
    let absent = dir.path().join("absent-ccting");
    let cases = [
        ("running child", "sleep", vec!["30"], absent.clone(), Some(false), false),
        ("failed start", "true", vec![], absent, None, false),
        ("started", "true", vec![], "true".into(), Some(true), true),
    ];
    for (name, held, args, program, expected, indexed) in cases {
        let ting = CliTing::new(program, dir.path());
        ting.catch_up_asked(std::time::Instant::now());
        ting.work_shown();
        let earlier_clock = *ting.idle.lock().unwrap();
        let mut command = Command::new(held);
        command.args(args).current_dir(dir.path())
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let (mut child, family) = cjin_runner::held_spawn(&mut command).unwrap();
        let id = child.id();
        if held == "true" {
            child.wait().unwrap();
        }
        let mut slot = Some((child, family));

        let answer = ting.ensure_index(&mut slot);
        let again = indexed.then(|| ting.ensure_index(&mut slot));
        let slot_id = slot.as_ref().map(|(child, _)| child.id());
        if let Some((mut child, mut family)) = slot {
            family.stop(&mut child);
        }

        match expected {
            None => {
                assert!(matches!(answer, Err(TingError::NotFound)), "{name}: {answer:?}");
                assert!(slot_id.is_none(), "{name}: the reaped child stayed in the slot");
            }
            Some(started) => {
                assert!(matches!(answer, Ok(got) if got == started), "{name}: {answer:?}");
                assert!(slot_id.is_some(), "{name}: the slot was emptied");
            }
        }
        if held == "sleep" {
            assert_eq!(slot_id, Some(id), "{name}: the running child was replaced");
        }
        assert_eq!(ting.indexed.load(Ordering::SeqCst), indexed, "{name}");
        let clock = *ting.idle.lock().unwrap();
        if indexed {
            assert!(matches!(again, Some(Ok(false))), "{name}: second call {again:?}");
            assert!(clock.asked >= earlier_clock.asked && !clock.work_seen, "{name}: {clock:?}");
        } else {
            assert_eq!(clock, earlier_clock, "{name}: the clock was restarted");
        }
    }
}
