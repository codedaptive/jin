// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;

#[test]
fn ensure_sync_starts_one_sync_and_none_after_an_index() {
    let dir = tempfile::tempdir().unwrap();
    let absent = dir.path().join("absent-ccting");
    let cases = [
        ("failed start", absent.clone(), false, None, false),
        ("index already taken", absent, true, Some(false), false),
        ("started", "true".into(), false, Some(true), true),
    ];
    for (name, program, indexed, expected, synced) in cases {
        let mut command = Command::new("true");
        command.current_dir(dir.path()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let (mut earlier, family) = cjin_runner::held_spawn(&mut command).unwrap();
        earlier.wait().unwrap();
        let earlier_id = earlier.id();
        let mut sync = Some((earlier, family));
        let ting = CliTing::new(program, dir.path());
        ting.indexed.store(indexed, Ordering::SeqCst);

        let answer = ting.ensure_sync(&mut sync);
        let again = expected.map(|_| ting.ensure_sync(&mut sync));
        let held = sync.as_ref().map(|(child, _)| child.id());
        if let Some((child, _)) = &mut sync {
            child.wait().unwrap();
        }

        match expected {
            None => {
                assert!(matches!(answer, Err(TingError::NotFound)), "{name}: {answer:?}");
                assert!(held.is_none(), "{name}: the reaped child stayed in sync");
            }
            Some(started) => {
                assert!(matches!(answer, Ok(got) if got == started), "{name}: {answer:?}");
                assert!(matches!(again, Some(Ok(false))), "{name}: second call {again:?}");
                assert!(held.is_some(), "{name}: the slot was emptied");
            }
        }
        if indexed {
            assert_eq!(held, Some(earlier_id), "{name}: the slot was touched");
        }
        assert_eq!(ting.synced.load(Ordering::SeqCst), synced, "{name}");
        let clock = *ting.idle.lock().unwrap();
        assert_eq!((clock.asked.is_some(), clock.work_seen), (synced, false), "{name}");
    }
}
