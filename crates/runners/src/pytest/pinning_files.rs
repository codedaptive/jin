/// The files that pin a pytest check's interpreter and dependencies, relative to the repository root. They go into
/// every cover, so a new pin makes the check run again though its `covers` does not name them: `.python-version`
/// pins the interpreter (pyenv and uv read it), and the others are the pin files of pip (`requirements.txt`),
/// Poetry, uv, Pipenv, pdm and rye (`requirements.lock`, `requirements-dev.lock`). `pyproject.toml` and `setup.cfg`
/// are not here: they hold version ranges and configuration, not pins, and a check that depends on them names them
/// in its `covers`.
pub const fn pinning_files() -> &'static [&'static str] {
    &[
        ".python-version",
        "requirements.txt",
        "poetry.lock",
        "uv.lock",
        "Pipfile.lock",
        "pdm.lock",
        "requirements.lock",
        "requirements-dev.lock",
    ]
}
