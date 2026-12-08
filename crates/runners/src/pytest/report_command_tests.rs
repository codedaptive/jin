use super::report_command;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn adds_vs_to_bring_pytest_to_v_level_unless_verbosity_is_set() {
    // (case, the check's `run`, the expected command)
    let rows: Vec<(&str, &str, &str)> = vec![
        ("plain pytest with a path", "pytest tests", "pytest -v tests"),
        ("python -m pytest", "python -m pytest -x", "python -m pytest -v -x"),
        ("a venv's pytest", ".venv/bin/pytest", ".venv/bin/pytest -v"),
        ("already -v", "pytest -v tests", "pytest -v tests"),
        ("already -vv", "pytest -vv", "pytest -vv"),
        ("already --verbose", "pytest --verbose tests", "pytest --verbose tests"),
        ("-q is outweighed by one more v", "pytest -q tests", "pytest -vv -q tests"),
        ("-qq is outweighed by one more v", "pytest -qq", "pytest -vvv -qq"),
        ("--quiet counts as one q", "python -m pytest --quiet -x", "python -m pytest -vv --quiet -x"),
        ("a launcher with -q", "uv run pytest -q", "uv run pytest -vv -q"),
        ("-q with -v nets 0, so one v", "pytest -q -v", "pytest -v -q -v"),
        ("-q with --verbose nets 0, so one v", "pytest -q --verbose", "pytest -v -q --verbose"),
        ("-vv with -q nets -v's level", "pytest -vv -q", "pytest -vv -q"),
        ("-qq with -v nets -1, so two vs", "pytest -qq -v", "pytest -vv -qq -v"),
        ("already --verbosity=0", "pytest --verbosity=0", "pytest --verbosity=0"),
        ("already --verbosity=2", "pytest --verbosity=2", "pytest --verbosity=2"),
        ("no pytest word", "make test", "make test"),
        ("a make target named pytest", "make pytest", "make pytest"),
        ("a tox env named pytest", "tox -e pytest", "tox -e pytest"),
        ("a just recipe named pytest", "just pytest", "just pytest"),
        ("python -m pytest alone", "python -m pytest", "python -m pytest -v"),
        ("a versioned python", "python3.12 -m pytest -x", "python3.12 -m pytest -v -x"),
        ("uv run", "uv run pytest", "uv run pytest -v"),
        ("poetry run", "poetry run pytest", "poetry run pytest -v"),
        ("pipenv run", "pipenv run pytest", "pipenv run pytest -v"),
        ("pdm run", "pdm run pytest", "pdm run pytest -v"),
        ("hatch run", "hatch run pytest", "hatch run pytest -v"),
        ("rye run", "rye run pytest", "rye run pytest -v"),
        ("hatch environment command", "hatch run test:pytest", "hatch run test:pytest"),
        ("py awaits Windows", "py -m pytest", "py -m pytest"),
        ("uv run with an option", "uv run --frozen pytest", "uv run --frozen pytest -v"),
        ("uv run after --", "uv run -- pytest", "uv run -- pytest -v"),
        ("env with a variable", "env X=1 pytest", "env X=1 pytest -v"),
        ("python starts a script, not pytest", "python script.py pytest", "python script.py pytest"),
    ];
    for (case, run, expected) in rows {
        assert_eq!(report_command(&words(run)), words(expected), "{case}");
    }
}
