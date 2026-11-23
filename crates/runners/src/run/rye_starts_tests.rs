// rye 0.44.0: rows from the help output and rye/src/cli/run.rs quoted in rye_starts.rs.
use super::rye_starts::rye_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_rye_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("rye run pytest", 0, Some(2)),
        ("rye --env-file .env run pytest", 0, Some(4)),
        ("rye run --pyproject a/pyproject.toml pytest", 0, Some(4)),
        ("rye run -l", 0, None),
        ("rye run", 0, None),
        ("rye sync", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(rye_starts(&words(run), at), expected, "{run}");
    }
}
