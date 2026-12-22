// codechi:test zit
#![cfg(unix)]
#[path = "common/grep_harness.rs"]
mod grep_harness;

use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

#[test]
fn mentioned_all_reports_an_unlistable_capped_folder() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let (repo, program) = grep_harness::setup(
        temp.path(),
        &["a/1.rs", "b/2.rs"],
        r#"case "$scope" in
root|b) capped ;;
a) whole a/1.rs ;;
*) exit 9 ;;
esac"#,
        false,
        false,
    );
    let folder = repo.join("b");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();
    let answer = CliTing::new(&program, &repo)
        .with_question_bound(Duration::from_secs(2))
        .mentioned_all(&["overlay".to_string()], "");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        answer,
        Err(TingError::NotReady(NotReady::CutShort(
            "ccting grep cut its answer short at b for the mentions of overlay".into()
        )))
    );
}
