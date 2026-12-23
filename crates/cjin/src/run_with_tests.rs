// codechi:test zut
use super::*;
use cjin_store::{BuildReads, ReadOnlyRefusal, Unusable};
use std::sync::mpsc;

#[test]
fn run_with() {
    let db = Memory::default();
    db.learn_program("test", "saved").unwrap();
    let missing = OpenError::Missing("proof.db".into());
    let newer = OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    use Response::*;
    enum Response { Return, Fail(String), Say(String), RefuseThenFail }
    let late = "4:store not ready, nothing run: late\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let tagged = "4:store unusable for this call: busy\ntool fault: store-not-ready; slower path: retry";
    for (opened, response, expected, visits, notices) in [
        (Ok(db.clone()), Return, Ok(true), vec![true], 0),
        (Err(missing), Return, Ok(false), vec![false], 0),
        (Err(newer), Return, Err("4:store not ready, nothing run: the database proof.db has schema 8, \
            newer than this program's 7; install the newer program\ntool fault: store-not-ready; slower path: \
            The same command once the store is ready; if it stays slow, cjin prune first"), vec![], 0),
        (Ok(db.clone()), Fail(Unusable::new("late").into()), Err(late), vec![true], 1),
        (Ok(db.clone()), RefuseThenFail, Err(late), vec![true], 0),
        (Ok(db.clone()), Fail(tagged.into()), Err(tagged), vec![true], 0),
        (Ok(db.clone()), Fail("plain".into()), Err("plain"), vec![true], 0),
        (Ok(db.clone()), Fail(ReadOnlyRefusal::new("save_inventory").into()), Err("tool fault: internal"), vec![true], 0),
        (Ok(db), Say(ReadOnlyRefusal::new("learn_program").into()), Err("tool fault: internal"), vec![true], 0),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |_| send.send(()).unwrap());
        let mut seen = Vec::new();
        let mut first = response;
        let result = super::run_with(opened, &call, &mut |store| {
            let saved = store.programs("test")?.contains("saved");
            seen.push(saved);
            match std::mem::replace(&mut first, Return) {
                Fail(e) => Err(e),
                RefuseThenFail => {
                    call.heard(&ReadOnlyRefusal::new("learn_program").to_string());
                    Err(store_not_ready("store not ready, nothing run: late"))
                }
                Say(line) => {
                    call.heard(&line);
                    Ok(saved)
                }
                Return => Ok(saved),
            }
        });
        assert_eq!(seen, visits);
        match expected {
            Err("tool fault: internal") => assert!(result.unwrap_err().contains("tool fault: internal")),
            other => assert_eq!(result, other.map_err(String::from)),
        }
        assert_eq!(lines.try_iter().count(), notices);
        assert_eq!(call.unusable(), notices != 0);
    }
}
