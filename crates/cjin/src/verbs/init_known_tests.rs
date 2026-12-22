// codechi:test zut
use super::init_known::init_known;
use super::ting_fault::TingFault;
use cjin_ting::{NotReady, Passage, Reach, TestFile, TestListing, Ting, TingError};
use std::collections::BTreeSet;
use std::path::Path;

struct ListingTing(Result<TestListing, TingError>);

impl Ting for ListingTing {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { panic!("test_listing is required") }
    fn test_listing(&self) -> Result<TestListing, TingError> { self.0.clone() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("unexpected reach") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("unexpected passage") }
}

#[test]
fn init_known_cases() {
    let listing = TestListing {
        files: vec![TestFile { path: "tests/a.rs".into(), level: None }],
        stale: vec!["new/place.rs".into()],
    };
    let cases = [
        ("left-out file", Ok(listing.clone()), BTreeSet::from(["new/place.rs".into()]), Ok(BTreeSet::from(["tests/a.rs".into()]))),
        ("changed stale file", Ok(listing.clone()), BTreeSet::new(), Err("4:Ting is not ready for /r: Ting's index is stale: new/place.rs. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into())),
        ("left-out folder", Ok(listing), BTreeSet::from(["new".into()]), Ok(BTreeSet::from(["tests/a.rs".into()]))),
        ("incomplete index", Err(TingError::NotReady(NotReady::Incomplete("missing src".into()))), BTreeSet::new(), Err("4:Ting is not ready for /r: Ting's index is incomplete: missing src. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand".into())),
    ];
    let mut failed = Vec::new();
    for (label, listing, left_out, expected) in cases {
        let fault = TingFault { top: Path::new("/r"), command: "cjin init", left_out: &left_out };
        if std::panic::catch_unwind(|| assert_eq!(init_known(&ListingTing(listing), &fault), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
