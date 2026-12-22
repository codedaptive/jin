// codechi:test zit
#![cfg(unix)]

#[path = "common/grep_harness.rs"]
mod grep_harness;

#[test]
fn grep_names_every_leaf_it_cannot_split() {
    let cases = [
        grep_harness::Case {
            name: "capped file stays cut short",
            tree: &["top.rs"],
            under: "",
            body: r#"case "$scope" in root|top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at top.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        grep_harness::Case {
            name: "capped file asked as under is cut short",
            tree: &["top.rs"],
            under: "top.rs",
            body: r#"case "$scope" in top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at top.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        grep_harness::Case {
            name: "always truncated terminates at a nested file",
            tree: &["b/x/one.rs", "b/y.rs"],
            under: "",
            body: r#"case "$scope" in root|b|b/x|b/x/one.rs|b/y.rs) capped ;; *) exit 9 ;; esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at b/x/one.rs, b/y.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        grep_harness::Case {
            name: "unreadable nested file stays cut short",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root|b|b/2.rs) unreadable ;;
a) whole a/1.rs ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at b/2.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        grep_harness::Case {
            name: "two unreadable files are both named",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root|a|a/1.rs|b|b/2.rs) unreadable ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at a/1.rs, b/2.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        grep_harness::Case {
            name: "capped readable file and unreadable sibling are both named",
            tree: &["a.rs", "b.rs"],
            under: "",
            body: r#"case "$scope" in
root|b.rs) unreadable ;;
a.rs) capped ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at a.rs, b.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        grep_harness::Case {
            name: "leaves from later batches are named once",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
a|a/1.rs) unreadable ;;
b|b/2.rs) case "$3" in *overlay*) unreadable ;; *) whole b/2.rs ;; esac ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at a/1.rs, b/2.rs for the mentions of overlay, underlay",
                &["overlay", "underlay"],
            ),
        },
        grep_harness::Case {
            name: "all names are sorted and deduplicated in a cut short answer",
            tree: &["top.rs"],
            under: "",
            body: r#"case "$scope" in root|top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at top.rs for the mentions of overlay, underlay",
                &["underlay", "overlay", "underlay"],
            ),
        },
        grep_harness::Case {
            name: "truncated empty top is cut short at dot",
            tree: &[],
            under: "",
            body: r#"case "$scope" in root) unreadable ;; *) exit 9 ;; esac"#,
            expected: grep_harness::Expected::CutShort(
                "ccting grep cut its answer short at . for the mentions of overlay",
                &["overlay"],
            ),
        },
    ];
    grep_harness::run_cases(cases, std::time::Duration::from_secs(60));
}
