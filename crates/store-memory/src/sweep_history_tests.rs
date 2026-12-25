// codechi:test zut
use super::{now_ms::now_ms, Memory};
use cjin_store::{CallKind, CallStart, History, Invocation, Live, Prune};

fn start(store: &Memory, started_ms: i64) {
    store.start_call(&CallStart {
        pid: 1, started_ms, folder: "/work".into(), commit: None, kind: CallKind::Prove,
    }).unwrap();
}

fn invoke(store: &Memory, started_ms: i64) {
    start(store, started_ms);
    store.save_invocation(&Invocation {
        caller: "caller", kind: "prove", reason: "", picked: 0, answered: 0, ran: 0, refused: 0, seconds: 0,
    }).unwrap();
    store.close_call(None).unwrap();
}

#[test]
fn sweep_history_cuts_findings_by_whole_ms() {
    let cases = [
        ("a same-ms event before an untagged oldest row stays", vec![(5, 2)], None,
            vec![("same ms", None, (5, 1))], vec!["same ms"]),
        ("an event an ms earlier goes", vec![(5, 2)], None,
            vec![("earlier", None, (4, 1))], vec![]),
        ("feedback stays", vec![(5, 2)], None,
            vec![("feedback", Some(vec!["test"]), (4, 1))], vec!["feedback"]),
        ("with no rows the pruning call's start cuts", vec![], Some(5),
            vec![("earlier", None, (4, 1)), ("same ms", None, (5, 2))], vec!["same ms"]),
    ];
    let mut failures = Vec::new();
    for (name, invocations, started, findings, expected) in cases {
        let mut state = super::State::default();
        state.invocations = invocations.into_iter().map(|key| {
            (key, String::new(), String::new(), String::new(), 0, 0, 0, 0, 0)
        }).collect();
        state.findings = findings.into_iter().map(|(message, tests, key)| {
            ("kind".into(), message.into(), tests.map(|tests| tests.into_iter().map(String::from).collect()), key)
        }).collect();
        super::sweep_history::sweep_history(&mut state, started);
        let remaining: Vec<_> = state.findings.iter().map(|(_, message, _, _)| message.as_str()).collect();
        if remaining != expected {
            failures.push(format!("{name}: expected {expected:?}, got {remaining:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn prune_all_removes_events_from_before_the_oldest_kept_call_and_the_pruning_call() {
    let prune = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    let later = |count: i64| (0..count).map(|i| 60_000 + i).collect::<Vec<_>>();
    for (name, before, steps) in [
        (
            "the twentieth newest call's start moves the cutoff",
            vec![-60_000],
            vec![(later(19), None, true), (vec![70_000], None, false)],
        ),
        ("the pruning call's start keeps what it saved", vec![], vec![(later(20), Some(-1), true)]),
        ("without the pruning call the same finding goes", vec![], vec![(later(20), None, false)]),
    ] {
        let now = now_ms();
        let store = Memory::default();
        for offset in before {
            invoke(&store, now + offset);
        }
        store.save_finding("error", "a", &[], "between calls").unwrap();
        for (invocations, pruning, kept) in steps {
            for offset in invocations {
                invoke(&store, now + offset);
            }
            if let Some(offset) = pruning {
                start(&store, now + offset);
            }
            store.prune_all(&prune).unwrap();
            let expected = if kept { vec![("error".to_string(), "between calls".to_string())] } else { vec![] };
            assert_eq!(store.findings().unwrap(), expected, "{name}");
            store.close_call(None).unwrap();
        }
    }
}
