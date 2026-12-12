use super::durations_command;

#[test]
fn adds_durations_only_to_pytest_without_a_duration_limit() {
    for (run, expected) in [
        ("pytest", "pytest --durations=0"),
        ("pytest -v tests", "pytest --durations=0 -v tests"),
        ("python -m pytest tests", "python -m pytest --durations=0 tests"),
        ("uv run pytest", "uv run pytest --durations=0"),
        ("pytest -v --durations=5", "pytest -v --durations=5"),
        ("pytest --durations 5", "pytest --durations 5"),
        ("make pytest", "make pytest"),
        ("python test.py", "python test.py"),
    ] {
        let words: Vec<_> = run.split_whitespace().map(String::from).collect();
        assert_eq!(durations_command(&words), expected.split_whitespace().collect::<Vec<_>>(), "{run}");
    }
}
