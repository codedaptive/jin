use super::tool_at;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// A launcher rule for the rows: `uv` and `python…` launch, nothing else does.
fn launches(name: &str) -> bool {
    name == "uv" || name.starts_with("python")
}

#[test]
fn finds_the_tool_only_where_the_run_starts_it() {
    let rows: Vec<(&str, Vec<String>, Option<usize>)> = vec![
        ("program is the tool", words("pytest -q"), Some(0)),
        ("path to the tool", words(".venv/bin/pytest tests"), Some(0)),
        ("launcher then tool", words("python3 -m pytest"), Some(2)),
        ("launcher with options before tool", words("uv run --frozen .venv/bin/pytest -x"), Some(3)),
        ("launcher with no tool word", words("uv run tests"), None),
        ("other program with a tool word", words("make pytest"), None),
        ("empty run", vec![], None),
    ];
    for (case, run, expected) in rows {
        assert_eq!(tool_at(&run, "pytest", launches), expected, "{case}");
    }
}
