// codechi:test zut
use crate::RunWatchReports;

#[test]
fn default_reports_mean_no_watch_not_an_empty_watch() {
    assert_eq!(RunWatchReports::default(), RunWatchReports::Off);
}
