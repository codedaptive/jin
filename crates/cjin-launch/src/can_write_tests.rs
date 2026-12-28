// codechi:test zut
use crate::latch::Latch;
use cjin_runner::Permit;

#[test]
fn can_write() {
    let mut failed = Vec::new();
    for (label, unusable, refused, shut, expected) in [
        ("default", false, false, false, true),
        ("unusable", true, false, false, false),
        ("refused", false, true, false, false),
        ("both", true, true, false, false),
        ("shut permit", false, false, true, false),
    ] {
        let latch = Latch::default();
        if unusable {
            latch.unusable.set("unusable".to_string()).unwrap();
        }
        if refused {
            latch.refused.set("refused".to_string()).unwrap();
        }
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        if shut { permit.shut(std::time::Instant::now()); }
        let actual = latch.can_write(&permit);
        if actual != expected {
            failed.push(format!("{label}: expected {expected}, got {actual}"));
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
