// codechi:test zut
use super::*;
use cjin_store::BuildReads;
use std::sync::mpsc;

#[test]
fn run_with() {
    let db = Memory::default();
    db.learn_program("test", "saved").unwrap();
    let missing = OpenError::Missing("proof.db".into());
    let newer = OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    for (opened, error, expected, visits, notices, absent) in [
        (Ok(db.clone()), None, Ok(true), vec![true], 0, false),
        (Err(missing), None, Ok(false), vec![false], 0, true),
        (Err(newer), None, Ok(false), vec![false], 1, false),
        (Ok(db.clone()), Some(Unusable::new("late").into()), Ok(false), vec![true, false], 1, false),
        (Ok(db), Some("plain".into()), Err("plain".into()), vec![true], 0, false),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |_| send.send(()).unwrap());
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
        assert_eq!(call.store_absent(), absent);
    }
}
