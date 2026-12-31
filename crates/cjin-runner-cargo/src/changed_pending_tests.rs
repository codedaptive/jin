// codechi:test zut
use super::changed_pending;
use cjin_runner::ListingError;

#[test]
fn changed_pending_names_the_changed_file_and_unlisted_root() {
    assert_eq!(changed_pending("r", "src/lib.rs".into()), ListingError::Pending {
        message: "src/lib.rs changed while r's listing was built; r is not listed, and how many tests are left is not yet known.".into(),
        unkept: Some(cjin_runner::Unkept::Changed("src/lib.rs".into())), stop: None, faults: vec![], tracer_reason: None, tests: Vec::new(),
    });
}
