use crate::{build_batch::BuildBatch, call_store::fixture::with_reads, Cargo};
use cjin_rows::WatchMode;
use cjin_runner::{BuildRecords, Runner};

#[test]
fn first_matching_trace_claims_its_workspace_and_known_program_once() {
    with_reads(Ok(None), |base| {
        let cargo = Cargo::new(base.ctx).with_watch_mode(WatchMode::Directories);
        let records = |unit: &str| BuildRecords { reads: vec![], writes: vec![(unit.into(), vec![])] };
        cargo.store.prebuilt.lock().unwrap().extend([
            BuildBatch { roots: vec!["one".into(), "two".into()], programs_only: false, records: records("workspace") },
            BuildBatch { roots: vec!["tools/cli".into()], programs_only: true, records: records("dependency") },
            BuildBatch { roots: vec!["other".into()], programs_only: false, records: records("other") },
        ]);
        assert_eq!(cargo.take_listing_build_records("one"), BuildRecords::default());
        assert_eq!(cargo.store.take_prebuilt("none", &Default::default()), BuildRecords::default());
        let known = ["tools/cli/bin/tool".into(), "other/bin/tool".into()].into();
        let claimed = cargo.store.take_prebuilt("two", &known);
        assert_eq!(claimed.writes, vec![("workspace".into(), vec![]), ("dependency".into(), vec![])]);
        assert_eq!(cargo.store.take_prebuilt("one", &known), BuildRecords::default());
        assert_eq!(cargo.store.take_prebuilt("other", &known), records("other"));
        cargo.store.prebuilt.lock().unwrap().push(BuildBatch {
            roots: vec!["two".into()], programs_only: false, records: records("abandoned"),
        });
        cargo.finish_builds();
        assert_eq!(cargo.store.take_prebuilt("two", &known), BuildRecords::default());
    });
}
