// codechi:test zit
#![cfg(unix)]

use cjin_ting::{Declaration, NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

#[path = "common/grep_harness.rs"]
mod grep_harness;

#[test]
fn grep_splits_capped_answers_by_folder() {
    enum Expected {
        Mentions(&'static [&'static str]),
        Declarations(&'static [&'static str]),
        CutShort(&'static str, &'static [&'static str]),
        Silent,
    }

    struct Case {
        name: &'static str,
        tree: &'static [&'static str],
        under: &'static str,
        body: &'static str,
        expected: Expected,
    }

    let cases = [
        Case {
            name: "root union includes dot folders and skips unindexed children",
            tree: &["a/1.rs", "b/2.rs", "top.rs", "e/", ".hidden/secret.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
a) whole a/1.rs ;;
b) whole b/2.rs ;;
top.rs) whole top.rs ;;
e) printf '✗ nothing indexed under "e/" (or any path prefix)\n' >&2; exit 1 ;;
.hidden) whole .hidden/secret.rs ;;
*) exit 9 ;;
esac"#,
            expected: Expected::Mentions(&[".hidden/secret.rs", "a/1.rs", "b/2.rs", "top.rs"]),
        },
        Case {
            name: "nested declarations under a supplied path",
            tree: &["b/x/one.rs", "b/y.rs"],
            under: "b",
            body: r#"case "$scope" in
b) capped ;;
b/x) whole b/x/one.rs ;;
b/y.rs) whole b/y.rs ;;
*) exit 9 ;;
esac"#,
            expected: Expected::Declarations(&["b/x/one.rs", "b/y.rs"]),
        },
        Case {
            name: "capped file stays cut short",
            tree: &["top.rs"],
            under: "",
            body: r#"case "$scope" in root|top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at top.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        Case {
            name: "capped file asked as under is cut short",
            tree: &["top.rs"],
            under: "top.rs",
            body: r#"case "$scope" in top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at top.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        Case {
            name: "one question bound covers the split",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
a) sleep 1.3; whole a/1.rs ;;
b) sleep 1.3; whole b/2.rs ;;
*) exit 9 ;;
esac"#,
            expected: Expected::Silent,
        },
        Case {
            name: "two levels deep answers whole",
            tree: &["b/x/one.rs", "b/y.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
b) capped ;;
b/x) capped ;;
b/x/one.rs) whole b/x/one.rs ;;
b/y.rs) whole b/y.rs ;;
*) exit 9 ;;
esac"#,
            expected: Expected::Mentions(&["b/x/one.rs", "b/y.rs"]),
        },
        Case {
            name: "always truncated terminates at a nested file",
            tree: &["b/x/one.rs", "b/y.rs"],
            under: "",
            body: r#"case "$scope" in root|b|b/x|b/x/one.rs|b/y.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at b/x/one.rs, b/y.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        Case {
            name: "unreadable nested file stays cut short",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root|b|b/2.rs) unreadable ;;
a) whole a/1.rs ;;
*) exit 9 ;;
esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at b/2.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        Case {
            name: "two unreadable files are both named",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root|a|a/1.rs|b|b/2.rs) unreadable ;;
*) exit 9 ;;
esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at a/1.rs, b/2.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        Case {
            name: "capped readable file and unreadable sibling are both named",
            tree: &["a.rs", "b.rs"],
            under: "",
            body: r#"case "$scope" in
root|b.rs) unreadable ;;
a.rs) capped ;;
*) exit 9 ;;
esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at a.rs, b.rs for the mentions of overlay",
                &["overlay"],
            ),
        },
        Case {
            name: "leaves from later batches are named once",
            tree: &["a/1.rs", "b/2.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
a|a/1.rs) unreadable ;;
b|b/2.rs) case "$3" in *overlay*) unreadable ;; *) whole b/2.rs ;; esac ;;
*) exit 9 ;;
esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at a/1.rs, b/2.rs for the mentions of overlay, underlay",
                &["overlay", "underlay"],
            ),
        },
        Case {
            name: "window runs out after an unreadable leaf",
            tree: &["a/1.rs", "b/2.rs", "c/3.rs"],
            under: "",
            body: r#"case "$scope" in
root|b|b/2.rs) unreadable ;;
a) sleep 1.3; whole a/1.rs ;;
c) sleep 1.3; whole c/3.rs ;;
*) exit 9 ;;
esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at b/2.rs for the mentions of overlay; the window ran out, so the list may be partial",
                &["overlay"],
            ),
        },
        Case {
            name: "all names are sorted and deduplicated in a cut short answer",
            tree: &["top.rs"],
            under: "",
            body: r#"case "$scope" in root|top.rs) capped ;; *) exit 9 ;; esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at top.rs for the mentions of overlay, underlay",
                &["underlay", "overlay", "underlay"],
            ),
        },
        Case {
            name: "truncated empty top is cut short at dot",
            tree: &[],
            under: "",
            body: r#"case "$scope" in root) unreadable ;; *) exit 9 ;; esac"#,
            expected: Expected::CutShort(
                "ccting grep cut its answer short at . for the mentions of overlay",
                &["overlay"],
            ),
        },
    ];

    let mut failures = Vec::new();
    for case in cases {
        let result = std::panic::catch_unwind(|| {
            let temp = tempfile::tempdir().unwrap();
            let names: Vec<String> = match case.expected {
                Expected::CutShort(_, names) => names.iter().map(|name| name.to_string()).collect(),
                _ => vec!["overlay".to_string()],
            };
            let (repo, program) = grep_harness::setup(
                temp.path(), case.tree, case.body, matches!(case.expected, Expected::Declarations(_)), names.len() > 1,
            );
            let ting = CliTing::new(&program, &repo).with_question_bound(Duration::from_secs(2));
            match case.expected {
                Expected::Mentions(paths) => {
                    let expected = BTreeMap::from([("overlay".to_string(), paths.iter().map(|p| p.to_string()).collect())]);
                    assert_eq!(ting.mentioned_all(&names, case.under), Ok(expected));
                }
                Expected::Declarations(paths) => {
                    let expected = BTreeMap::from([("overlay".to_string(), paths.iter().map(|p| Declaration {
                        path: p.to_string(), qualified: "overlay".to_string(),
                    }).collect())]);
                    assert_eq!(ting.declared_all(&names, case.under), Ok(expected));
                }
                Expected::CutShort(text, _) => {
                    assert_eq!(ting.mentioned_all(&names, case.under), Err(TingError::NotReady(NotReady::CutShort(
                        text.to_string(),
                    ))), "{}", case.name);
                }
                Expected::Silent => {
                    let start = Instant::now();
                    let answer = ting.mentioned_all(&names, case.under);
                    let elapsed = start.elapsed();
                    assert_eq!(answer, Err(TingError::NotReady(NotReady::Silent(2))));
                    assert!(elapsed <= Duration::from_secs(5), "returned after {elapsed:?}");
                }
            }
        });
        if result.is_err() {
            failures.push(case.name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
