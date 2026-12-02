// poetry 2.5.1: rows from the help output quoted in poetry_starts.rs.
use super::poetry_starts::poetry_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_poetry_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("poetry run pytest", 0, Some(2)),
        ("poetry run -- pytest", 0, Some(3)),
        ("poetry -C app run pytest", 0, Some(4)),
        ("poetry run -q pytest", 0, Some(3)),
        ("poetry --directory=app run pytest", 0, Some(3)),
        ("poetry run pytest -- x", 0, None),
        ("poetry run -- pytest -- x", 0, Some(3)),
        ("poetry install", 0, None),
        ("poetry run", 0, None),
        ("poetry -h run pytest", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(poetry_starts(&words(run), at), expected, "{run}");
    }
}
