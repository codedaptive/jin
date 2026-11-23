// pipenv 2026.11.0: rows from the help output quoted in pipenv_starts.rs.
use super::pipenv_starts::pipenv_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_pipenv_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("pipenv run pytest", 0, Some(2)),
        ("pipenv run --system pytest", 0, Some(3)),
        ("pipenv --python 3.12 run pytest", 0, Some(4)),
        ("pipenv run FOO=1 pytest", 0, None),
        ("pipenv run --python 3.12 pytest", 0, None),
        ("pipenv --where run pytest", 0, None),
        ("pipenv sync", 0, None),
        ("pipenv run", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(pipenv_starts(&words(run), at), expected, "{run}");
    }
}
