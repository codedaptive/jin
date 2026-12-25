// codechi:test zit
#![cfg(unix)]

#[path = "common/grep_harness.rs"]
mod grep_harness;

#[test]
fn grep_splits_share_one_question_window() {
    let cases = [
        grep_harness::Case {
            name: "one question bound covers the split",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
a) sleep 1.3; whole a/1.rs ;;
b) sleep 1.3; whole b/2.rs ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::Silent,
        },
    ];
    grep_harness::run_cases(cases, std::time::Duration::from_secs(2));
}

#[test]
fn grep_split_window_runs_out_after_an_unreadable_leaf() {
    let cases = [
        grep_harness::Case {
            name: "window runs out after an unreadable leaf",
            tree: &["a/1.rs", "b/2.rs", "c/3.rs"],
            under: "",
            body: r#"case "$scope" in
root|b) unreadable ;;
a) sleep 60; whole a/1.rs ;;
c) whole c/3.rs ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::Placed(&["overlay"], &[("overlay", Err(
                "ccting grep cut its answer short at b for the mentions of overlay; the window ran out, so the list may be partial",
            ))]),
        },
        grep_harness::Case {
            name: "a name the window never answered is unplaced",
            tree: &["a/1.rs"],
            under: "",
            body: r#"case "$3" in
*overlay*underlay*) capped ;;
*underlay*) case "$scope" in root) capped ;; a) unreadable ;; *) exit 9 ;; esac ;;
*overlay*) sleep 60 ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::Placed(&["overlay", "underlay"], &[
                ("overlay", Err("ccting grep did not answer for the mentions of overlay before the window ran out")),
                ("underlay", Err("ccting grep cut its answer short at a for the mentions of underlay; the window ran out, so the list may be partial")),
            ]),
        },
    ];
    grep_harness::run_cases(cases, std::time::Duration::from_secs(10));
}
