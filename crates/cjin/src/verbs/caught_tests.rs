// codechi:test zut
#[test]
fn caught() {
    let cases: [(&str, fn() -> i32, i32); 3] = [
        ("zero", || 0, 0),
        ("seven", || 7, 7),
        ("panic", || panic!("boom"), 4),
    ];
    for (label, run, expected) in cases {
        assert_eq!(super::caught::caught(run), expected, "{label}");
    }
}

