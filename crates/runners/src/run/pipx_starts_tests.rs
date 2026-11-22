use super::pipx_starts::pipx_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_app_pipx_runs() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("plain form", "pipx run pytest -q", 0, Some(2)),
        ("flags", "pipx run --quiet --no-cache pytest", 0, Some(4)),
        ("valued options", "pipx run --spec pytest==8.0 --python python3.12 pytest", 0, Some(6)),
        ("attached value", "pipx run --spec=pytest==8.0 pytest", 0, Some(3)),
        ("short valued", "pipx run -i https://example.invalid/simple pytest", 0, Some(4)),
        ("pipx not first", "env pipx run pytest", 1, Some(3)),
        ("unknown option", "pipx run --wat pytest", 0, None),
        ("help", "pipx run -h", 0, None),
        ("double dash", "pipx run -- pytest", 0, None),
        ("other subcommand", "pipx install pytest", 0, None),
        ("no app", "pipx run --quiet", 0, None),
        ("bare pipx", "pipx", 0, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(pipx_starts(&words(run), at), expected, "{case}");
    }
}
