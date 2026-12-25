// codechi:test zit
#![cfg(unix)]

#[path = "common/grep_harness.rs"]
mod grep_harness;

#[test]
fn grep_splits_capped_answers_by_folder() {
    let cases = [
        grep_harness::Case {
            name: "a split child with nothing indexed stops the call naming the child",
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
            expected: grep_harness::Expected::NothingIndexed("e/"),
        },
        grep_harness::Case {
            name: "root union includes dot folders",
            tree: &["a/1.rs", "b/2.rs", "top.rs", ".hidden/secret.rs"],
            under: "",
            body: r#"case "$scope" in
root) capped ;;
a) whole a/1.rs ;;
b) whole b/2.rs ;;
top.rs) whole top.rs ;;
.hidden) whole .hidden/secret.rs ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::Mentions(&[".hidden/secret.rs", "a/1.rs", "b/2.rs", "top.rs"]),
        },
        grep_harness::Case {
            name: "nested declarations under a supplied path",
            tree: &["b/x/one.rs", "b/y.rs"],
            under: "b",
            body: r#"case "$scope" in
b) capped ;;
b/x) whole b/x/one.rs ;;
b/y.rs) whole b/y.rs ;;
*) exit 9 ;;
esac"#,
            expected: grep_harness::Expected::Declarations(&["b/x/one.rs", "b/y.rs"]),
        },
    ];
    grep_harness::run_cases(cases, std::time::Duration::from_secs(60));
}
