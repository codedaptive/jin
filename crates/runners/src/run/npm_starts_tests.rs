use super::npm_starts::npm_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_npm_exec_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("npm exec -- tap --bail test/foo.js", 0, Some(3)),
        ("npm exec --package=foo -- bar --bar-argument", 0, Some(4)),
        ("npm x vitest run", 0, Some(2)),
        ("npm exec -w a -w b -- eslint ./a.js", 0, Some(7)),
        ("npm exec vitest -- --run", 0, Some(2)),
        ("env CI=1 npm exec -- vitest", 2, Some(5)),
        ("npm exec foo@latest bar --package=@npmcli/foo", 0, None),
        ("npm exec -c eslint", 0, None),
        ("npm x -p foo bar", 0, None),
        ("npm test", 0, None),
        ("npm run vitest", 0, None),
        ("npm run-script test", 0, None),
        ("npm", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(npm_starts(&words(run), at), expected, "{run}");
    }
}
