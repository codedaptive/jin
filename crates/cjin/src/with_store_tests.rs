// codechi:test zut
use super::*;
use cjin_store::BuildReads;
use std::sync::mpsc;

#[test]
fn run_with() {
    use OnUnusable::{Empty, Refuse};
    let db = Memory::default();
    db.learn_program("test", "saved").unwrap();
    let missing = OpenError::Missing("proof.db".into());
    let newer = OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    let reason = "the database proof.db has schema 8, newer than this program's 7; install the newer program";
    let late = Unusable::new("late").to_string();
    for (on, opened, error, expected, visits, notices) in [
        (Empty, Ok(db.clone()), None, Ok(true), vec![Ok(true)], 0),
        (Empty, Err(missing.clone()), None, Ok(false), vec![Ok(false)], 0),
        (Empty, Err(newer.clone()), None, Ok(false), vec![Ok(false)], 1),
        (Empty, Ok(db.clone()), Some(late.clone()), Ok(false), vec![Ok(true), Ok(false)], 1),
        (Empty, Ok(db.clone()), Some("plain".into()), Err("plain"), vec![Ok(true)], 0),
        (Refuse, Ok(db.clone()), None, Ok(true), vec![Ok(true)], 0),
        (Refuse, Err(missing), None, Ok(false), vec![Ok(false)], 0),
        (Refuse, Err(newer), None, Err(reason), vec![Err(reason.into())], 1),
        (Refuse, Ok(db), Some(late), Err("late"), vec![Ok(true), Err("late".into())], 1),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |_| send.send(()).unwrap());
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
    }
}
