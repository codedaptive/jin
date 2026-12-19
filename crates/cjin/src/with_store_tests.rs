// codechi:test zut
use super::*;
use crate::store_call::CallKind;
use cjin_store::{BuildReads, Deadline};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn run_with_never_says_run_fresh_for_a_call_that_runs_none() {
    for kind in [CallKind::Show, CallKind::Proven, CallKind::Forget, CallKind::TestsFor, CallKind::Init] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(kind, move |line| send.send(line.to_owned()).unwrap());
        let late = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
        let _ = super::run_with(Ok(late), &call, &mut |store| store.programs("test").map(|_| ()));
        let said: Vec<String> = lines.try_iter().collect();
        assert_eq!(said.len(), 1, "{kind:?}: {said:?}");
        assert!(said[0].starts_with("Jin cannot use its store for this call (programs: the store's reads passed their 0 s budget): "), "{kind:?}: {said:?}");
        assert!(!said[0].contains("run fresh"), "{kind:?}: {said:?}");
        assert!(!said[0].contains("runs fresh"), "{kind:?}: {said:?}");
    }
}

#[test]
fn run_with() {
    let db = Memory::default();
    db.learn_program("test", "saved").unwrap();
    let missing = OpenError::Missing("proof.db".into());
    let newer = OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    for (opened, error, expected, visits, notices) in [
        (Ok(db.clone()), None, Ok(true), vec![true], 0),
        (Err(missing), None, Ok(false), vec![false], 0),
        (Err(newer), None, Ok(false), vec![false], 1),
        (Ok(db.clone()), Some(Unusable::new("late").into()), Ok(false), vec![true, false], 1),
        (Ok(db), Some("plain".into()), Err("plain".into()), vec![true], 0),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(crate::store_call::CallKind::RunsTests, move |_| send.send(()).unwrap());
        let mut seen = Vec::new();
        let mut first_error = error;
        let result = super::run_with(opened, &call, &mut |store| {
            let saved = store.programs("test")?.contains("saved");
            seen.push(saved);
            match first_error.take() {
                Some(e) => Err(e),
                None => Ok(saved),
            }
        });
        assert_eq!(seen, visits);
        assert_eq!(result, expected);
        assert_eq!(lines.try_iter().count(), notices);
        assert_eq!(call.unusable(), notices != 0);
    }
}
