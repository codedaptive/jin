// codechi:test zut
use crate::RunError;
use cjin_rows::Reason;

#[test]
fn no_result_preserves_the_reason() {
    let mut failed = Vec::new();
    for (label, reason, output, expected) in [
        ("empty", Reason::Exit(3), "", "unknown test p:t"),
        ("whitespace", Reason::Signal("SIGKILL".into()), " \t\n  \n", "unknown test p:t"),
        ("two lines", Reason::Exit(3), "first line\n  second line  \n", "unknown test p:t\nfirst line\n  second line"),
        ("last twenty", Reason::Exit(3), "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n", "unknown test p:t\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25"),
    ] {
        let row = std::panic::catch_unwind(|| {
            assert_eq!(RunError::no_result("p:t", reason.clone(), output), RunError::Unknown {
                message: expected.into(), reason,
            }, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
