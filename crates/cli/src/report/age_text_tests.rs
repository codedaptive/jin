use super::age_text;

#[test]
fn age_text_uses_the_largest_whole_unit() {
    let rows = [
        (0, "0 s"),
        (59, "59 s"),
        (60, "1 min"),
        (119, "1 min"),
        (3599, "59 min"),
        (3600, "1 h"),
        (7199, "1 h"),
        (7200, "2 h"),
        (86399, "23 h"),
        (86400, "1 d"),
        (172800, "2 d"),
    ];
    let mut failures = Vec::new();
    for (seconds, expected) in rows {
        let got = age_text(seconds);
        if got != expected {
            failures.push(format!("{seconds}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
