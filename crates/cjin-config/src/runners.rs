pub(crate) const RUNNERS: [(&str, &str, &[&str]); 3] = [
    ("rs", "cargo", &["Cargo.toml"]),
    ("py", "pytest", &["pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"]),
    ("swift", "swift", &["Package.swift"]),
];
