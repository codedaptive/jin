use super::observations;
use cjin_runner::RunError;

static LINE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn observations_keeps_tracer_faults_and_holds_leftovers() {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    for (unseen, scans, leftovers, pending, recorded) in [
        (Some("/x/xcodebuild (NotInjected)"), None, &[][..], false, Some("/x/xcodebuild (NotInjected)")),
        (Some("/x/helper (NotInjected)"), None, &[7][..], true, Some("/x/helper (NotInjected)")),
        (Some("/bin/sync (ReadLost)"), None, &[][..], false, Some("/bin/sync (ReadLost)")),
        (None, Some("cannot read pytest scans: x"), &[][..], false, Some("cannot read pytest scans")),
        (Some("/bin/sync (ReadLost)"), None, &[7][..], true, Some("/bin/sync (ReadLost)")),
        (Some("/usr/bin/ssh-keygen (Protected)"), None, &[][..], false, None),
    ] {
        let result = observations("test", &unseen.into_iter().collect::<Vec<_>>(), scans.map(String::from), leftovers, None, None, Vec::new);
        match result {
            Ok(()) => assert!(!pending, "{unseen:?} {scans:?}"),
            Err(RunError::Pending { message, tracer_fault, .. }) => {
                assert!(pending, "{unseen:?}: {message}");
                assert!(!tracer_fault, "{message}");
                if let Some(entry) = unseen { assert!(!message.contains(entry), "{message}"); }
            }
            other => panic!("{unseen:?} {scans:?}: {other:?}"),
        }
        let line = cjin_runner::take_tracer_fault_line();
        if let Some(entry) = recorded {
            let line = line.unwrap();
            assert!(line.contains("test") && line.contains(entry), "{line}");
        } else {
            assert!(!line.as_deref().is_some_and(|line| line.contains(unseen.unwrap())), "{line:?}");
        }
    }
}
