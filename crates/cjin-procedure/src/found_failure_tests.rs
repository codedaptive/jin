// codechi:test zut
use crate::found_failure::found_failure;

#[test]
fn found_failure_reads_the_text_after_the_exit_1_tag() {
    for (label, result, expected) in [
        ("a found failure", Err("1:a does not compile".to_string()), Some("a does not compile")),
        ("every line after the tag", Err("1:Ting not ready: gone\nlisted".to_string()), Some("Ting not ready: gone\nlisted")),
        ("a tag after a tool fault's", Err("4:1:git status: failed".to_string()), None),
        ("no error", Ok(()), None),
    ] {
        assert_eq!(found_failure(&result), expected, "{label}");
    }
}
