// codechi:test zut
use crate::{Ending, RunError};
use cjin_rows::Reason;

#[test]
fn no_result_preserves_the_reason() {
    let mut failed = Vec::new();
    for (label, reason, output, expected) in [
        ("empty", Reason::Exit(3), "", "unknown test p:t"),
        ("whitespace", Reason::Signal("SIGKILL".into()), " \t\n  \n", "unknown test p:t\n \t\n  \n"),
        ("two lines", Reason::Exit(3), "first line\n  second line  \n", "unknown test p:t\nfirst line\n  second line  \n"),
        ("crlf", Reason::Exit(3), "a\r\nb\r\n", "unknown test p:t\na\r\nb\r\n"),
        ("crlf twenty-five lines", Reason::Exit(3), "1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8\r\n9\r\n10\r\n11\r\n12\r\n13\r\n14\r\n15\r\n16\r\n17\r\n18\r\n19\r\n20\r\n21\r\n22\r\n23\r\n24\r\n25\r\n", "unknown test p:t\n1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8\r\n9\r\n10\r\n11\r\n12\r\n13\r\n14\r\n15\r\n16\r\n17\r\n18\r\n19\r\n20\r\n21\r\n22\r\n23\r\n24\r\n25\r\n"),
        ("twenty-five lines", Reason::Exit(3), "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n", "unknown test p:t\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n"),
    ] {
        let row = std::panic::catch_unwind(|| {
            assert_eq!(RunError::no_result("p:t", reason.clone(), output), RunError::from(Ending::Unknown {
                message: expected.into(), reason,
            }), "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
