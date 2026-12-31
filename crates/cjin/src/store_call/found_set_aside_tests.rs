// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::SetAside;
use std::sync::mpsc;

#[test]
fn a_set_aside_store_is_said_once_at_the_open_and_kept_for_a_reporting_ending() {
    let line = "store set aside: /r/.cjin/store.db is no longer read; results are kept in /r/.cjin/store-2.db";
    let paths = Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into()));
    for (reporting, finds, said, to_name) in [
        (false, 0, vec![], None),
        (false, 1, vec![line], None),
        (false, 2, vec![line], None),
        (true, 0, vec![], None),
        (true, 1, vec![line], paths.clone()),
        (true, 2, vec![line], paths),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying_with_reporting(reporting, move |line| send.send(line.to_owned()).unwrap());
        for _ in 0..finds {
            call.found_set_aside(&SetAside { old: "/r/.cjin/store.db".into(), new: "/r/.cjin/store-2.db".into() });
        }
        assert_eq!(lines.try_iter().collect::<Vec<_>>(), said, "reporting={reporting}, finds={finds}");
        assert_eq!(call.set_aside_to_name(), to_name, "reporting={reporting}, finds={finds}");
    }
}
