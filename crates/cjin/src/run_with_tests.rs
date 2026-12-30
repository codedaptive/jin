// codechi:test zut
use super::*;
use cjin_cases::ToolFault;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_store::{BuildReads, ReadOnlyRefusal, SetAside, Unusable};
use std::sync::mpsc;

#[test]
fn stop_keeps_the_recorded_refusal_before_it() {
    let call = StoreCall::saying(|_| panic!());
    let result = super::run_with(Ok(Memory::default()), ReadOnly, &call, &mut |_, _| {
        call.refuse(&ReadOnlyRefusal::new("save_inventory").to_string()).unwrap();
        Err::<(), _>(RunFault::Failed("1:Ting not ready, nothing run: index stale".into()))
    });
    assert_eq!(result.unwrap_err().message(), concat!(
        "1:a write reached a store Jin opened read-only and the store refused it (save_inventory).\n",
        "tool fault: internal; slower path: the tests run by their own tool, without Jin\n",
        "Ting not ready, nothing run: index stale",
    ));
}

#[test]
fn failed_open_names_rewrites_before_the_fault() {
    let call = StoreCall::saying(|_| panic!("failed open must not say feedback"));
    let opened: Result<Memory, OpenError> = Err(OpenError::WithUnread {
        unread: vec![cjin_store::Unread {
            kind: cjin_store::UnreadKind::EnvDigestRewritten { variable: "SECRET_A".into() },
            name: "receipt".into(),
            reason: "its value is replaced by its digest.".into(),
        }],
        error: Box::new(OpenError::Unreadable("broken".into())),
    });
    let result = super::run_with(opened, Write, &call, &mut |_, _| -> Result<(), RunFault> {
        panic!("failed open must not run the body")
    });
    assert_eq!(result.unwrap_err().message(), concat!(
        "4:finding: receipt: SECRET_A: its value is replaced by its digest.\n",
        "store not ready, nothing run: database error: broken\n",
        "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first",
    ));
}

#[test]
fn run_with() {
    let db = Memory::default();
    db.learn_program("test", "saved").unwrap();
    let missing = OpenError::Missing("proof.db".into());
    let newer = OpenError::Newer { path: "proof.db".into(), found: 8, ours: 7 };
    let paths = SetAside { old: "proof.db".into(), new: "proof.2.db".into() };
    let after = |error| OpenError::AfterSetAside { set_aside: paths.clone(), error: Box::new(error) };
    let broken = after(OpenError::Unreadable("broken".into()));
    let gone = after(OpenError::Missing("proof.2.db".into()));
    use Response::*;
    enum Response { Return, Fail(String), Say(String), RefuseThenFail, MissingThenRefuse, RefuseThenUnusable, RefuseThenMissingReturn, RefuseThenGit, FaultRefuseThenFail }
    let late = "4:store not ready, nothing run: late\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let refusal_first = "4:finding: store not ready, nothing run: late\nfinding: tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first\na write reached a store Jin opened read-only and the store refused it (learn_program).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let missing_first = "4:finding: a write reached a store Jin opened read-only and the store refused it (learn_program).\nfinding: tool fault: internal; slower path: the tests run by their own tool, without Jin\nstore not ready, nothing run: late\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let git_after_refusal = "4:finding: git failed\nfinding: tool fault: git; slower path: g\na write reached a store Jin opened read-only and the store refused it (learn_program).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let tagged = "4:store unusable for this call: busy\ntool fault: store-not-ready; slower path: retry";
    let no_old = "4:store not ready, nothing run: no database at proof.db\ntool fault: store-not-ready; slower path: \
        The same command once the store is ready; if it stays slow, cjin prune first";
    let no_new = "4:store not ready, nothing run: no database at proof.2.db\ntool fault: store-not-ready; slower path: \
        The same command once the store is ready; if it stays slow, cjin prune first";
    let unreadable = "4:store not ready, nothing run: database error: broken\ntool fault: store-not-ready; slower path: \
        The same command once the store is ready; if it stays slow, cjin prune first";
    for (opened, mode, response, expected, visits, notices) in [
        (Ok(db.clone()), Write, Return, Ok(true), vec![true], 0),
        (Err(missing), ReadOnly, Return, Ok(false), vec![false], 0),
        (Err(OpenError::Missing("proof.db".into())), Write, Return, Err(no_old), vec![], 0),
        (Err(broken), Write, Return, Err(unreadable), vec![], 0),
        (Err(gone), Write, Return, Err(no_new), vec![], 0),
        (Err(newer), Write, Return, Err("4:store not ready, nothing run: the database proof.db has schema 8, \
            newer than this program's 7; install the newer program\ntool fault: store-not-ready; slower path: \
            The same command once the store is ready; if it stays slow, cjin prune first"), vec![], 0),
        (Ok(db.clone()), Write, Fail(Unusable::new("late").into()), Err(late), vec![true], 1),
        (Ok(db.clone()), ReadOnly, RefuseThenFail, Err(refusal_first), vec![true], 0),
        (Ok(db.clone()), ReadOnly, FaultRefuseThenFail, Err(refusal_first), vec![true], 0),
        (Ok(db.clone()), ReadOnly, MissingThenRefuse, Err(missing_first), vec![true], 1),
        (Ok(db.clone()), ReadOnly, RefuseThenUnusable, Err(refusal_first), vec![true], 1),
        (Ok(db.clone()), ReadOnly, RefuseThenMissingReturn, Err(refusal_first), vec![true], 1),
        (Ok(db.clone()), ReadOnly, RefuseThenGit, Err(git_after_refusal), vec![true], 0),
        (Ok(db.clone()), Write, Fail(tagged.into()), Err(tagged), vec![true], 0),
        (Ok(db.clone()), Write, Fail("plain".into()), Err("plain"), vec![true], 0),
        (Ok(db.clone()), ReadOnly, Fail(ReadOnlyRefusal::new("save_inventory").into()), Err("tool fault: internal"), vec![true], 0),
        (Ok(db), ReadOnly, Say(ReadOnlyRefusal::new("learn_program").into()), Err("tool fault: internal"), vec![true], 0),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying(move |_| send.send(()).unwrap());
        let mut seen = Vec::new();
        let mut first = response;
        let result = super::run_with(opened, mode, &call, &mut |store, settlement| {
            assert!(std::ptr::addr_eq(store, settlement));
            let saved = store.programs("test")?.contains("saved");
            seen.push(saved);
            match std::mem::replace(&mut first, Return) {
                Fail(e) => Err(e.into()),
                RefuseThenFail => {
                    call.heard(&ReadOnlyRefusal::new("learn_program").to_string());
                    Err(ToolFault::store_not_ready().error("store not ready, nothing run: late").into())
                }
                FaultRefuseThenFail => {
                    call.heard(&ToolFault::read_only_refusal("learn_program"));
                    Err(ToolFault::store_not_ready().error("store not ready, nothing run: late").into())
                }
                RefuseThenGit => {
                    call.heard(&ReadOnlyRefusal::new("learn_program").to_string());
                    Err("4:git failed\ntool fault: git; slower path: g".to_string().into())
                }
                MissingThenRefuse => {
                    call.heard(&Unusable::new("late").to_string());
                    call.heard(&ReadOnlyRefusal::new("learn_program").to_string());
                    Err(ToolFault::store_not_ready().error("store not ready, nothing run: late").into())
                }
                RefuseThenUnusable => {
                    call.heard(&ReadOnlyRefusal::new("learn_program").to_string());
                    Err(Unusable::new("late").to_string().into())
                }
                RefuseThenMissingReturn => {
                    call.heard(&ReadOnlyRefusal::new("learn_program").to_string());
                    call.heard(&Unusable::new("late").to_string());
                    Ok(saved)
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
            Err("tool fault: internal") => assert!(result.unwrap_err().message().contains("tool fault: internal")),
            other => assert_eq!(result, other.map_err(|text| RunFault::Failed(text.into()))),
        }
        assert_eq!(lines.try_iter().count(), notices);
        assert_eq!(call.unusable(), notices != 0);
    }
}
