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
        let _ = super::run_with(Ok(late), &call, OnUnusable::Empty, &mut |store| store.programs("test").map(|_| ()));
        let said: Vec<String> = lines.try_iter().collect();
        assert_eq!(said.len(), 1, "{kind:?}: {said:?}");
        assert!(said[0].starts_with("Jin cannot use its store for this call (programs: the store's reads passed their 0 s budget): "), "{kind:?}: {said:?}");
        assert!(!said[0].contains("run fresh"), "{kind:?}: {said:?}");
        assert!(!said[0].contains("runs fresh"), "{kind:?}: {said:?}");
    }
}

#[test]
fn run_with() {
    use OnUnusable::{Empty, Refuse};
    let db = Memory::default();
    db.learn_program("test", "saved").unwrap();
    let missing = OpenError::Missing("proof.db".into());
    let newer = OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    let reason = "the database proof.db has schema 8, newer than this program's 7; install the newer program";
    let late = Unusable::new("late").to_string();
    for (on, opened, error, expected, visits, notices, absent) in [
        (Empty, Ok(db.clone()), None, Ok(true), vec![Ok(true)], 0, false),
        (Empty, Err(missing.clone()), None, Ok(false), vec![Ok(false)], 0, true),
        (Empty, Err(newer.clone()), None, Ok(false), vec![Ok(false)], 1, false),
        (Empty, Ok(db.clone()), Some(late.clone()), Ok(false), vec![Ok(true), Ok(false)], 1, false),
        (Empty, Ok(db.clone()), Some("plain".into()), Err("plain"), vec![Ok(true)], 0, false),
        (Refuse, Ok(db.clone()), None, Ok(true), vec![Ok(true)], 0, false),
        (Refuse, Err(missing), None, Ok(false), vec![Ok(false)], 0, true),
        (Refuse, Err(newer), None, Err(reason), vec![Err(reason.into())], 1, false),
        (Refuse, Ok(db), Some(late), Err("late"), vec![Ok(true), Err("late".into())], 1, false),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(CallKind::RunsTests, move |_| send.send(()).unwrap());
        let mut seen: Vec<Result<bool, String>> = Vec::new();
        let mut first_error = error;
        let result = super::run_with(opened, &call, on, &mut |store| {
            let saved = store.programs("test").map(|programs| programs.contains("saved"));
            seen.push(saved.clone().map_err(|e| Unusable::of(&e).unwrap().reason));
            match first_error.take() {
                Some(e) => Err(e),
                None => saved,
            }
        });
        assert_eq!(seen, visits);
        let result = match on {
            Empty => result,
            Refuse => result.map_err(|e| Unusable::of(&e).unwrap().reason),
        };
        assert_eq!(result, expected.map_err(String::from));
        assert_eq!(lines.try_iter().count(), notices);
        assert_eq!(call.unusable(), notices != 0);
        assert_eq!(call.store_absent(), absent);
    }
}
