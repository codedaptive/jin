// codechi:test zut
use crate::nothing_run::nothing_run;

#[test]
fn names_the_reason_after_the_nothing_run_line() {
    assert_eq!(nothing_run("disk I/O error"), "store not ready, nothing run: disk I/O error");
}
