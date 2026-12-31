// codechi:test zut
use super::*;

#[test]
fn observations_hand_up_the_untraced_program_and_hold_only_on_edit_or_refusal() {
    let id = "p:test";
    let ids = ["p:a".into(), "p:b".into()];
    let lost = "child (ReadLost)";
    let unannounced = "/opt/helper (NotInjected)";
    assert_eq!(cjin_tracer::accepted_unseen(lost), None);
    for (label, entries, scan, edited, refusal, named, held) in [
        ("nothing", vec![], None, None, None, vec![], None),
        ("edited", vec![], None, Some("src/x.py"), None, vec![], Some("src/x.py changed while p:test ran; tests left: p:a, p:b (2).".to_owned())),
        ("unseen program", vec![lost], None, None, None, vec![lost, "p:a, p:b"], None),
        ("unannounced child", vec![unannounced], None, None, None, vec![unannounced, "did not announce its start"], None),
        ("scan error", vec![], Some("bad line 3"), None, None, vec!["the trace of python could not be read: bad line 3"], None),
        ("edited and unseen", vec![lost], None, Some("src/x.py"), None, vec![lost], Some("src/x.py changed while p:test ran; tests left: p:a, p:b (2).".to_owned())),
        ("refused and unseen", vec![lost], None, None, Some("r".to_owned()), vec![lost], Some("r".to_owned())),
        ("refused and scan error", vec![], Some("bad line 3"), None, Some("r".to_owned()), vec!["bad line 3"], Some("r".to_owned())),
    ] {
        let reason = edited.map(|file| Unkept::Changed(String::from(file)));
        let (untraced, pending) = observations(id, &ids, "python", &entries, scan.map(str::to_owned), reason, refusal);
        match untraced {
            Some(line) => {
                assert!(line.starts_with("p:test: "), "{label}: {line}");
                assert!(named.iter().all(|part| line.contains(part)), "{label}: {line}");
            }
            None => assert!(named.is_empty(), "{label}"),
        }
        match (pending, held) {
            (None, None) => {}
            (Some(RunError { ending: Ending::Pending { message, fault: None, tracer_fault: false, retry_on_change: None, unkept, .. }, .. }),
                Some(expected)) => {
                assert_eq!(message, expected, "{label}");
                assert_eq!(unkept, edited.map(|file| Unkept::Changed(file.into())), "{label}");
            }
            (pending, held) => panic!("{label}: {pending:?} expected {held:?}"),
        }
    }
}
