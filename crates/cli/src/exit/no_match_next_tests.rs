use super::no_match_next::no_match_next;

#[test]
fn no_match_next_names_each_word_asked() {
    let rows: [(&str, &[&str], &str); 3] = [
        ("none", &[], "no check matches: see ccjin checks"),
        ("one", &["typo"], "no check matches \"typo\": see ccjin checks"),
        ("several", &["a", "b"], "no check matches \"a\", \"b\": see ccjin checks"),
    ];
    for (name, asked, expected) in rows {
        let asked: Vec<String> = asked.iter().map(|w| w.to_string()).collect();
        assert_eq!(no_match_next(&asked), expected, "{name}");
    }
}
