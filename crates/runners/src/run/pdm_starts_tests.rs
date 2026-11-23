// pdm 2.29.7: rows from the help output quoted in pdm_starts.rs.
use super::pdm_starts::pdm_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_pdm_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("pdm run pytest", 0, Some(2)),
        ("pdm run -p app pytest", 0, Some(4)),
        ("pdm -c x.toml run pytest", 0, Some(4)),
        ("pdm run --env A=1 pytest", 0, Some(4)),
        ("pdm run --venv test pytest", 0, None),
        ("pdm run -l", 0, None),
        ("pdm run", 0, None),
        ("pdm install", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(pdm_starts(&words(run), at), expected, "{run}");
    }
}
