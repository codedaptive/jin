// codechi:test zit
#![cfg(unix)]

#[path = "common/grep_harness.rs"]
mod grep_harness;

#[test]
fn grep_names_every_leaf_it_cannot_split() {
    use grep_harness::{Case, Expected::Placed};
    let cases = [
        Case {
            name: "capped file stays cut short",
            tree: &["top.rs"], under: "",
            body: r#"case "$scope" in root|top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at top.rs for the mentions of overlay"))]),
        },
        Case {
            name: "capped file asked as under is cut short",
            tree: &["top.rs"], under: "top.rs",
            body: r#"case "$scope" in top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at top.rs for the mentions of overlay"))]),
        },
        Case {
            name: "a capped child folder is final after one split",
            tree: &["b/x/one.rs", "b/y.rs"], under: "",
            body: r#"case "$scope" in root|b) capped ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at b for the mentions of overlay"))]),
        },
        Case {
            name: "unreadable nested file stays cut short",
            tree: &["a/1.rs", "b/2.rs"], under: "",
            body: r#"case "$scope" in root|b) unreadable ;; a) whole a/1.rs ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at b for the mentions of overlay"))]),
        },
        Case {
            name: "two unreadable folders are both named",
            tree: &["a/1.rs", "b/2.rs"], under: "",
            body: r#"case "$scope" in root|a|b) unreadable ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at a, b for the mentions of overlay"))]),
        },
        Case {
            name: "capped readable file and unreadable sibling are both named",
            tree: &["a.rs", "b.rs"], under: "",
            body: r#"case "$scope" in root|b.rs) unreadable ;; a.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at a.rs, b.rs for the mentions of overlay"))]),
        },
        Case {
            name: "leaves belong to each name",
            tree: &["a/1.rs", "b/2.rs"], under: "",
            body: r#"case "$scope" in root) capped ;; a) unreadable ;; b) case "$3" in *overlay*) unreadable ;; *) whole b/2.rs ;; esac ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay", "underlay"], &[
                ("overlay", Err("ccting grep cut its answer short at a, b for the mentions of overlay")),
                ("underlay", Err("ccting grep cut its answer short at a for the mentions of underlay")),
            ]),
        },
        Case {
            name: "a cut name is unplaced, the other placed whole",
            tree: &["top.rs"], under: "",
            body: r#"case "$scope" in root) capped ;; top.rs) case "$3" in *overlay*) capped ;; *) whole top.rs ;; esac ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay", "underlay"], &[
                ("overlay", Err("ccting grep cut its answer short at top.rs for the mentions of overlay")),
                ("underlay", Ok(&["top.rs"])),
            ]),
        },
        Case {
            name: "all names are sorted and deduplicated in a cut short answer",
            tree: &["top.rs"], under: "",
            body: r#"case "$scope" in root|top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Placed(&["underlay", "overlay", "underlay"], &[
                ("overlay", Err("ccting grep cut its answer short at top.rs for the mentions of overlay")),
                ("underlay", Err("ccting grep cut its answer short at top.rs for the mentions of underlay")),
            ]),
        },
        Case {
            name: "truncated empty top is cut short at dot",
            tree: &[], under: "",
            body: r#"case "$scope" in root) unreadable ;; *) exit 9 ;; esac"#,
            expected: Placed(&["overlay"], &[("overlay", Err("ccting grep cut its answer short at . for the mentions of overlay"))]),
        },
    ];
    grep_harness::run_cases(cases, std::time::Duration::from_secs(60));
}
