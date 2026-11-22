use super::npx_starts::npx_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_npx_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("npx tap --bail test/foo.js", 0, Some(1)),
        ("npx vitest run --package=x", 0, Some(1)),
        ("npx --package=foo bar --bar-argument", 0, Some(2)),
        ("npx -p foo bar", 0, Some(3)),
        ("npx --package foo bar", 0, Some(3)),
        ("npx --yes vitest run", 0, Some(2)),
        ("npx -y --no vitest", 0, Some(3)),
        ("npx -w a -- eslint", 0, Some(4)),
        ("env CI=1 npx vitest", 2, Some(3)),
        ("npx -c eslint", 0, None),
        ("npx --call=eslint", 0, None),
        ("npx --registry x vitest", 0, None),
        ("npx --yes", 0, None),
        ("npx --", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(npx_starts(&words(run), at), expected, "{run}");
    }
}
