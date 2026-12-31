// codechi:test zut
use super::ting_fault::TingFault;
use cjin_runner::RunFault;
use cjin_ting::{Note, Reach};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn usable() {
    let incomplete = Reach {
        notes: vec![Note { kind: "incomplete-index".into(), detail: "missing src".into() }],
        ..Reach::default()
    };
    let stale = Reach { stale: vec!["src/lib.rs".into()], ..Reach::default() };
    let cases = [
        (incomplete, BTreeSet::new(), Err(RunFault::Failed("4:Ting is not ready for /r: Ting's index is incomplete: missing src. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into()))),
        (stale.clone(), BTreeSet::from(["src/lib.rs".into()]), Ok(stale.clone())),
        (stale, BTreeSet::new(), Err(RunFault::Failed("4:Ting is not ready for /r: Ting's index is stale: src/lib.rs. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into()))),
        (Reach::default(), BTreeSet::new(), Ok(Reach::default())),
    ];
    for (index, (reach, left_out, expected)) in cases.into_iter().enumerate() {
        let fault = TingFault { top: Path::new("/r"), command: "cjin init", left_out: &left_out };
        assert_eq!(fault.usable(reach), expected, "row {index}");
    }
}
