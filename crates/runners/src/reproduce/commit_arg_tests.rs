use super::commit_arg::commit_arg;

#[test]
fn refuses_what_cannot_be_a_revision() {
    let rows: [(&str, Result<&str, &str>); 9] = [
        ("", Err("no commit")),
        ("-x", Err("starts with '-'")),
        ("--all", Err("starts with '-'")),
        ("main branch", Err("whitespace or a control character")),
        ("abc\tdef", Err("whitespace or a control character")),
        ("abc\n", Err("whitespace or a control character")),
        ("abc\u{7f}", Err("whitespace or a control character")),
        ("HEAD~1", Ok("HEAD~1")),
        ("0123456789abcdef0123456789abcdef01234567", Ok("0123456789abcdef0123456789abcdef01234567")),
    ];
    for (commit, expected) in rows {
        match (commit_arg(commit), expected) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "{commit:?}"),
            (Err(reason), Err(part)) => assert!(reason.contains(part), "{commit:?}: {reason}"),
            (got, want) => panic!("{commit:?}: got {got:?}, want {want:?}"),
        }
    }
}
