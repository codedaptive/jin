// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::{NotReady, NotYetWhy, Ting};
use cjin_ting_cli::CliTing;
use std::time::{Duration, Instant};

#[test]
fn await_ready_reports_the_last_silent_ask() {
    let dir = tempfile::tempdir().unwrap();
    let program = common::script(dir.path(), "[ \"$1\" = status ] || exit 9\nexec sleep 30");
    let ting = CliTing::new(program, dir.path()).with_ready_bound(Duration::from_secs(2));
    let until = Instant::now() + Duration::from_millis(2800);
    let answer = ting.await_ready(until);
    let returned = Instant::now();
    assert_eq!(answer, Err(NotReady::Silent(1)));
    assert!(returned <= until + Duration::from_millis(1500));
}

#[test]
fn await_ready_keeps_the_last_state_when_a_re_ask_is_silent() {
    let dir = tempfile::tempdir().unwrap();
    let program = common::script(dir.path(), &format!(r#"
[ "$1" = status ] || exit 9
echo x >> {:?}/status-calls
if [ "$(wc -l < {:?}/status-calls)" -gt 1 ]; then exec sleep 30; fi
echo '{{"initialized":true,"version":"1.1.6","layerBuild":{{"state":"queued","queuePlace":3}}}}'
"#, dir.path(), dir.path()));
    let ting = CliTing::new(program, dir.path()).with_ready_bound(Duration::from_secs(1));
    let until = Instant::now() + Duration::from_millis(2500);
    assert_eq!(ting.await_ready(until), Err(NotReady::NotYet(NotYetWhy::Queued(3))));
}
