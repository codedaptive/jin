// yarn 1.22.22: rows from the help output and the live runs quoted in yarn_starts.rs.
use super::yarn_starts::yarn_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_yarn_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("yarn vitest run", 0, Some(1)),
        ("yarn run vitest", 0, Some(2)),
        ("yarn --silent vitest", 0, Some(2)),
        ("yarn --cwd app run vitest", 0, Some(4)),
        ("yarn --cwd=app vitest", 0, Some(2)),
        ("yarn node node_modules/.bin/vitest", 0, Some(1)),
        ("yarn exec vitest", 0, None),
        ("yarn run", 0, None),
        ("yarn run --silent vitest", 0, None),
        ("yarn --emoji vitest", 0, None),
        ("yarn vitest run -- x", 0, None),
        ("yarn", 0, None),
        ("env CI=1 yarn vitest", 2, Some(3)),
    ];
    for (run, at, expected) in rows {
        assert_eq!(yarn_starts(&words(run), at), expected, "{run}");
    }
}
