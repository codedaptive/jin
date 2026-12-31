// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::{OpenError, SetAside};
use std::sync::mpsc;
use store_memory::Memory;

#[test]
fn opened_names_the_store_only_on_the_open_that_set_it_aside() {
    let line = "store set aside: /r/.cjin/store.db is no longer read; results are kept in /r/.cjin/store-2.db";
    let paths = Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into()));
    let after = |error| Err(OpenError::AfterSetAside {
        set_aside: SetAside { old: "/r/.cjin/store.db".into(), new: "/r/.cjin/store-2.db".into() },
        error: Box::new(error),
    });
    let set_aside_memory = || Memory::default().with_set_aside(SetAside {
        old: "/r/.cjin/store.db".into(), new: "/r/.cjin/store-2.db".into(),
    });
    let broken = OpenError::Unreadable("broken".into());
    let missing = OpenError::Missing("/r/.cjin/store-2.db".into());
    for (case, opened, reporting, said, to_name) in [
        ("unreadable after set-aside", after(broken.clone()), false, vec![line], None),
        ("missing after set-aside", after(missing.clone()), false, vec![line], None),
        ("reporting after set-aside", after(missing), true, vec![line], paths.clone()),
        ("unreadable", Err(broken), false, vec![], None),
        ("found as is", Ok(Memory::default()), false, vec![], None),
        ("found as is, reporting", Ok(Memory::default()), true, vec![], None),
        ("opened after set-aside", Ok(set_aside_memory()), false, vec![line], None),
        ("opened after set-aside, reporting", Ok(set_aside_memory()), true, vec![line], paths),
    ] {
        let (send, lines) = mpsc::channel();
        let call = StoreCall::saying_with_reporting(reporting, move |line| send.send(line.to_owned()).unwrap());
        call.opened(&opened);
        assert_eq!(lines.try_iter().collect::<Vec<_>>(), said, "{case}");
        assert_eq!(call.set_aside_to_name(), to_name, "{case}");
    }
}
