use super::{Cargo, Execution, LegacyListing};
use crate::call_store::fixture::with_reads;
use cjin_execution::{OwnWrite, Written};
use cjin_rows::{CannotWatch, RunWatchReports, WatchMode, WatchReport, WatchedChanges, Watcher};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Instant, SystemTime};

struct Probe(WatchMode, Instant);

impl Watcher for Probe {
    fn mode(&self) -> WatchMode { self.0 }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
    fn reports_for_run(&self, started: SystemTime, since: Instant) -> RunWatchReports {
        assert_eq!((self.0, started, since), (WatchMode::Legacy, SystemTime::UNIX_EPOCH, self.1));
        RunWatchReports::Legacy(WatchedChanges {
            named: ["same", "other", "missing", "source"].map(String::from).into(),
            written: ["same".into()].into(), late: true, ..Default::default()
        })
    }
}

#[test]
fn only_legacy_gets_a_listing_watcher() {
    with_reads(Ok(None), |cargo| {
        cargo.with_listing_events(|ctx| assert!(ctx.events.is_none()));
        for mode in [WatchMode::Off, WatchMode::Files, WatchMode::Directories, WatchMode::Legacy] {
            let watcher = Probe(mode, Instant::now());
            Cargo::new(Execution { events: Some(&watcher), ..cargo.ctx }).with_listing_events(|ctx| {
                let events = ctx.events.unwrap();
                assert_eq!(events.mode(), mode);
                assert_eq!(std::ptr::addr_eq(events, &watcher), mode != WatchMode::Legacy);
            });
        }
    });
}

#[test]
fn legacy_filters_only_names_with_a_dated_own_write() {
    let since = Instant::now();
    let ended = SystemTime::UNIX_EPOCH;
    let locks = Mutex::new(["same", "other", "missing"].map(|name| {
        (name.to_owned(), OwnWrite { hash: "same".into(), mode: 0o644, ended })
    }).into());
    let listing = LegacyListing {
        watcher: &Probe(WatchMode::Legacy, since), locks: &locks,
        current: &|name| {
            let written = Written { changed: ended, identity: (1, 7), size: 9, mode: 0o644 };
            ((name != "missing").then_some(written), name.to_owned())
        },
    };
    assert_eq!(listing.reports_for_run(ended, since), RunWatchReports::Legacy(WatchedChanges {
        named: ["missing".into(), "source".into()].into(),
        written: ["same".into()].into(), late: true, ..Default::default()
    }));
}
