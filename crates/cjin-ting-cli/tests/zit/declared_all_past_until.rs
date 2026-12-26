// codechi:test zit
#![cfg(unix)]

use crate::common;
use cjin_ting::{NotReady, Ting, TingError};
use std::time::{Duration, Instant};

#[test]
fn declared_all_past_until_reports_not_asked() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  grep) echo '{"groups":[]}' ;;
  *) exit 9 ;;
esac
"#);
    let names = vec!["example".to_string()];
    assert_eq!(
        ting.declared_all(&names, "", Instant::now() - Duration::from_secs(1)),
        Err(TingError::NotReady(NotReady::NotAsked))
    );
    common::settled(dir.path());
}
