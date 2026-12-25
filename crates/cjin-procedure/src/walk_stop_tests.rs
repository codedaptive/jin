// codechi:test zut
use super::walk_stop;
use crate::attempt_state::AttemptState;
use crate::bounded_rows_tests::Rows;
use crate::left_out_paths::LeftOutPaths;
use crate::{Proved, Runners, World};
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_report::{Report, StopKind};
use cjin_runner::Runner;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

struct NoRunners;

impl Runners for NoRunners {
    fn runner(&self, _: &str) -> &dyn Runner { unreachable!() }
}

const STOP: &str = "py:b listing was stopped at the bound --within gave this invocation";
const BOUND_LINE: &str = "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. \
    py:b listing was stopped at the bound --within gave this invocation";

#[test]
fn a_stopped_listing_keeps_its_bound_whatever_was_met_after_it() {
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["b".into()], program: None }],
        ..JinConfig::default()
    };
    let store = store_memory::Memory::default();
    let ting = ting_fake::Fake::default();
    let repo = repo_fake::Fake(Default::default(), Default::default(), BTreeMap::new());
    let rows = Rows::default();
    let fits = |_: Duration| true;
    let world = World {
        top: Path::new("/"), config: &config, store: &store, ting: &ting, repo: &repo, runners: &NoRunners,
        rows: &rows, platform: "test", ready: &fits, fits: &fits, say: &|_: &str| {},
    };
    let paths = LeftOutPaths::default();
    for (label, error, unlistable, stop_line, stop_kind, findings) in [
        ("a tool fault met after the bound is named", "4:the store was slow\ntool fault: store-not-ready; slower path: cjin prune",
            false, BOUND_LINE, StopKind::Bound, vec!["the store was slow\ntool fault: store-not-ready; slower path: cjin prune"]),
        ("an untagged error met after the bound is internal", "4:file_of failed", false, BOUND_LINE, StopKind::Bound,
            vec!["file_of failed\ntool fault: internal; slower path: the tests run by their own tool, without Jin"]),
        ("a failed listing is the stop", "1:a does not compile", true, "a does not compile", StopKind::Listing, vec![BOUND_LINE]),
        ("a later bound stop adds no fault", "cargo metadata was stopped at the bound --within gave this invocation",
            false, BOUND_LINE, StopKind::Bound, vec![]),
    ] {
        let mut proved = Proved { listings_saved: 1, ..Proved::default() };
        let (mut said_unlistable, mut left_out_names, mut unlisted) = (false, BTreeSet::new(), Vec::new());
        let mut state = AttemptState {
            proved: &mut proved, unlistable: &mut said_unlistable, left_out_names: &mut left_out_names, paths: &paths,
            until: std::time::Instant::now(), listed: BTreeSet::new(), refused: BTreeSet::new(), told: None,
            placement_causes: Vec::new(), unlisted: &mut unlisted, call_scope: None,
        };
        let mut report = Report::default();
        let result = walk_stop(&world, &mut state, error.into(), Some(STOP.into()), &mut report);
        assert_eq!(result, Ok(()), "{label}");
        assert!(report.faults.is_empty(), "{label}");
        assert_eq!(said_unlistable, unlistable, "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(stop_line), "{label}");
        assert_eq!(report.stop_kind, Some(stop_kind), "{label}");
        assert_eq!(report.findings, findings, "{label}");
        assert!(report.total_unknown, "{label}");
        if stop_kind == StopKind::Bound {
            assert_eq!(report.exit, 5, "{label}");
        }
    }
}
