// codechi:test zut
use super::init_known::init_known;
use super::ting_fault::TingFault;
use cjin_runner::RunFault;
use cjin_ting::{is_left_out, NotReady, Passage, Reach, TestFile, TestListing, Ting, TingError};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

struct ListingTing(Result<TestListing, TingError>, Vec<String>, RefCell<Option<BTreeSet<String>>>, Option<TingError>);

impl Ting for ListingTing {
    fn check_fresh(&self, _: Instant, left_out: &BTreeSet<String>) -> Result<(), TingError> {
        if let Some(error) = &self.3 { return Err(error.clone()); }
        let kept: Vec<String> = self.1.iter().filter(|path| !is_left_out(path, left_out)).cloned().collect();
        if kept.is_empty() { Ok(()) } else { Err(TingError::NotReady(NotReady::Stale(kept.join(", ")))) }
    }
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { panic!("test_listing is required") }
    fn test_listing(&self, left_out: &BTreeSet<String>) -> Result<TestListing, TingError> {
        *self.2.borrow_mut() = Some(left_out.clone());
        self.0.clone()
    }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("unexpected reach") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("unexpected passage") }
}

#[test]
fn init_known_cases() {
    let listing = TestListing {
        files: vec![TestFile { path: "tests/a.rs".into(), level: None }],
        stale: vec!["new/place.rs".into()],
    };
    let fresh = TestListing { stale: Vec::new(), ..listing.clone() };
    let behind = || vec!["new/place.rs".to_string(), "new/deep/other.rs".to_string()];
    let cases = [
        ("left-out file", true, Ok(listing.clone()), vec![], BTreeSet::from(["new/place.rs".into()]), Ok(BTreeSet::from(["tests/a.rs".into()]))),
        ("changed stale file", true, Ok(listing.clone()), vec![], BTreeSet::new(), Err(RunFault::Failed("4:Ting is not ready for /r: Ting's index is stale: new/place.rs. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into()))),
        ("left-out folder", true, Ok(listing), vec![], BTreeSet::from(["new".into()]), Ok(BTreeSet::from(["tests/a.rs".into()]))),
        ("incomplete index", true, Err(TingError::NotReady(NotReady::Incomplete("missing src".into()))), vec![], BTreeSet::new(), Err(RunFault::Failed("4:Ting is not ready for /r: Ting's index is incomplete: missing src. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into()))),
        ("catch-up stale, all left out", true, Ok(fresh.clone()), behind(), BTreeSet::from(["new".into()]), Ok(BTreeSet::from(["tests/a.rs".into()]))),
        ("catch-up stale, one kept", false, Ok(fresh), [behind(), vec!["src/b.rs".into()]].concat(), BTreeSet::from(["new".into()]), Err(RunFault::Failed("4:Ting is not ready for /r: Ting's index is stale: src/b.rs. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into()))),
    ];
    let mut failed = Vec::new();
    for (label, expects_listing, listing, behind, left_out, expected) in cases {
        let fault = TingFault { top: Path::new("/r"), command: "cjin init", left_out: &left_out };
        let ting = ListingTing(listing, behind, RefCell::new(None), None);
        let got = init_known(&ting, &fault, Instant::now() + Duration::from_secs(30));
        let recorded = ting.2.into_inner();
        let expected_set = expects_listing.then_some(left_out);
        if recorded != expected_set {
            failed.push(format!("{label}: test_listing got {recorded:?}, expected {expected_set:?}"));
        }
        if got != expected {
            failed.push(format!("{label}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
    for (error, expected) in [
        (TingError::NoIndex("/r".into()), "4:Ting cannot answer for /r: Ting has no index of this folder: run ccting init. Nothing was written.\ntool fault: no-ting; slower path: ccting init /r, then cjin init; or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Stale("reindex recommended".into())), "4:Ting is not ready for /r: Ting's index is stale: reindex recommended. Nothing was written.\ntool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Failed("sync".into())), "4:Ting is not ready for /r: Ting failed: sync. Nothing was written.\ntool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Incomplete("idle".into())), "4:Ting is not ready for /r: Ting's index is incomplete: idle. Nothing was written.\ntool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
    ] {
        let left_out = BTreeSet::new();
        let fault = TingFault { top: Path::new("/r"), command: "cjin init", left_out: &left_out };
        let ting = ListingTing(Ok(TestListing { files: vec![], stale: vec![] }), vec![], RefCell::new(None), Some(error.clone()));
        assert_eq!(init_known(&ting, &fault, Instant::now() + Duration::from_secs(30)), Err(RunFault::Failed(expected.into())), "{error:?}");
        assert_eq!(ting.2.into_inner(), None, "{error:?}");
    }
}
