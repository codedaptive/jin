use super::failed_command;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// A row: its case, the check's `run`, the names, and the expected command.
type Row = (&'static str, Vec<String>, Vec<String>, Option<Vec<String>>);

#[test]
fn narrows_run_to_the_named_node_ids() {
    let two = words("tests/test_a.py::test_x tests/test_a.py::test_y[2-3]");
    let one = words("tests/test_a.py::test_x");
    let rows: Vec<Row> = vec![
        (
            "plain pytest",
            words("pytest"),
            two.clone(),
            Some(words("pytest tests/test_a.py::test_x tests/test_a.py::test_y[2-3]")),
        ),
        ("a path dropped", words("pytest -q tests"), one.clone(), Some(words("pytest -q tests/test_a.py::test_x"))),
        (
            "-k pair and path dropped",
            words("python3 -m pytest -k slow tests/a.py"),
            one.clone(),
            Some(words("python3 -m pytest tests/test_a.py::test_x")),
        ),
        (
            "option values kept",
            words("pytest --rootdir . -p no:cacheprovider"),
            one.clone(),
            Some(words("pytest --rootdir . -p no:cacheprovider tests/test_a.py::test_x")),
        ),
        (
            "invocation words kept, = form kept",
            words("python3 -X dev -m pytest --tb=short tests"),
            one.clone(),
            Some(words("python3 -X dev -m pytest --tb=short tests/test_a.py::test_x")),
        ),
        (
            "xdist workers kept",
            words("pytest -n 4 tests"),
            one.clone(),
            Some(words("pytest -n 4 tests/test_a.py::test_x")),
        ),
        ("uv run", words("uv run pytest -x"), one.clone(), Some(words("uv run pytest -x tests/test_a.py::test_x"))),
        (
            "python -m pytest",
            words("python -m pytest"),
            one.clone(),
            Some(words("python -m pytest tests/test_a.py::test_x")),
        ),
        ("uv run, no options", words("uv run pytest"), one.clone(), Some(words("uv run pytest tests/test_a.py::test_x"))),
        ("poetry run", words("poetry run pytest"), one.clone(), Some(words("poetry run pytest tests/test_a.py::test_x"))),
        ("pipenv run", words("pipenv run pytest"), one.clone(), Some(words("pipenv run pytest tests/test_a.py::test_x"))),
        ("pdm run", words("pdm run pytest"), one.clone(), Some(words("pdm run pytest tests/test_a.py::test_x"))),
        ("hatch run", words("hatch run pytest"), one.clone(), Some(words("hatch run pytest tests/test_a.py::test_x"))),
        ("rye run", words("rye run pytest"), one.clone(), Some(words("rye run pytest tests/test_a.py::test_x"))),
        ("hatch environment command", words("hatch run test:pytest"), one.clone(), None),
        ("py awaits Windows", words("py -m pytest"), one.clone(), None),
        ("make target named pytest", words("make pytest"), one.clone(), None),
        ("tox env named pytest", words("tox -e pytest"), one.clone(), None),
        ("just recipe named pytest", words("just pytest"), one.clone(), None),
        ("unknown long option before a word", words("pytest --unknown-opt x"), one.clone(), None),
        ("no pytest", vec!["sh".into(), "-c".into(), "make test".into()], one.clone(), None),
        ("no names", words("pytest"), vec![], None),
        (
            "a row id with a space",
            words("pytest"),
            vec!["tests/t.py::test_x[a b]".into()],
            Some(vec!["pytest".into(), "tests/t.py::test_x[a b]".into()]),
        ),
        ("python starts a script, not pytest", words("python script.py pytest"), one.clone(), None),
    ];
    for (case, run, names, expected) in rows {
        assert_eq!(failed_command(&run, &names), expected, "{case}");
    }
}
