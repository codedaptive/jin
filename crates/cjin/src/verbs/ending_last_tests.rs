// codechi:test zut
use super::ending_last::ending_last;

#[test]
fn ending_last_names_the_other_roots_first_met_first_and_the_ending_root_last() {
    let rows: [(&str, &[&str], &str, &[&str]); 3] = [
        ("ending in the middle", &["rs:a", "rs:b", "rs:c"], "rs:b", &["rs:a", "rs:c", "rs:b"]),
        ("ending alone", &["rs:a"], "rs:a", &["rs:a"]),
        ("ending not among the failed", &["py:t"], "rs:a", &["py:t", "rs:a"]),
    ];
    for (case, failed, ending, want) in rows {
        let failed: Vec<String> = failed.iter().map(|s| s.to_string()).collect();
        let ending = ending.to_string();
        let got: Vec<&str> = ending_last(&failed, &ending).into_iter().map(String::as_str).collect();
        assert_eq!(got, want, "{case}");
    }
}
