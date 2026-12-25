// codechi:test zit
#![cfg(unix)]
#[path = "common/grep_harness.rs"]
mod grep_harness;

use cjin_ting::{NotReady, Ting};
use cjin_ting_cli::CliTing;
use std::fs;
use std::time::Duration;

#[test]
fn mentioned_all_reports_a_capped_folder_link_it_cannot_split() {
    let temp = tempfile::tempdir().unwrap();
    let (repo, program) = grep_harness::setup(
        temp.path(),
        &["a/1.rs"],
        r#"case "$scope" in
root|b) capped ;;
a) whole a/1.rs ;;
*) exit 9 ;;
esac"#,
        false,
        false,
    );
    let elsewhere = temp.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    fs::write(elsewhere.join("2.rs"), "").unwrap();
    std::os::unix::fs::symlink(&elsewhere, repo.join("b")).unwrap();
    let answer = CliTing::new(&program, &repo)
        .with_question_bound(Duration::from_secs(60))
        .mentioned_all(&["overlay".to_string()], "", std::time::Instant::now() + Duration::from_secs(3600));
    assert_eq!(
        answer,
        Ok([("overlay".to_string(), Err(NotReady::CutShort(
            "ccting grep cut its answer short at b for the mentions of overlay".into()
        )))].into())
    );
}
