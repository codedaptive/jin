use super::tool_at;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// A launcher rule for the rows: `uv` and `python…` launch, nothing else does.
fn launches(name: &str) -> bool {
    name == "uv" || name.starts_with("python")
}

type Row = (&'static str, Vec<String>, &'static str, fn(&str) -> bool, Option<usize>);

#[test]
fn finds_the_tool_only_where_the_run_starts_it() {
    let rows: Vec<Row> = vec![
        ("program is the tool", words("pytest -q"), "pytest", launches, Some(0)),
        ("path to the tool", words(".venv/bin/pytest tests"), "pytest", launches, Some(0)),
        ("Windows path to the tool", words("C:\\x\\.venv\\Scripts\\pytest.exe -q"), "pytest", launches, Some(0)),
        ("Windows launcher path", words("C:\\x\\uv.exe run pytest"), "pytest", launches, Some(2)),
        ("launcher then tool", words("python3 -m pytest"), "pytest", launches, Some(2)),
        ("launcher with options before tool", words("uv run --frozen .venv/bin/pytest -x"), "pytest", launches, Some(3)),
        ("launcher with no tool word", words("uv run tests"), "pytest", launches, None),
        ("other program with a tool word", words("make pytest"), "pytest", launches, None),
        ("empty run", vec![], "pytest", launches, None),
        ("env starts make, not go", words("env make go test"), "go", |name| name == "env", None),
        ("python starts a script, not pytest", words("python script.py pytest"), "pytest", launches, None),
        ("launcher starts a launcher", words("env uv run pytest"), "pytest", |name| name == "env" || name == "uv", Some(3)),
        ("launcher form not read for certain", words("python -c pytest"), "pytest", launches, None),
        ("launcher with no reader", words("nox run pytest"), "pytest", |name| name == "nox", None),
    ];
    for (case, run, tool, launcher, expected) in rows {
        assert_eq!(tool_at(&run, tool, launcher), expected, "{case}");
    }
}
