use crate::fixture::Fixture;
use cjin_store::{Observations, SavedRun};

pub(super) fn seed(fixture: &Fixture, id: &str, test: &str, outcomes: &[(&str, &str)], output: &str) {
    let db = fixture.store(id);
    for (key, outcome) in outcomes {
        let run = SavedRun {
            test, key, rows: &[], duration_ms: Some(1), platform: "p", outcome, reason: None, output, caller: "test", group: None,
        };
        db.save_run(&run, &[]).unwrap();
    }
}
