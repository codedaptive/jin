use super::program_base_name::program_base_name;

#[test]
fn extracts_program_base_name() {
    let rows = [
        ("Windows cmd", "C:\\x\\vitest.cmd", "vitest"),
        ("Windows exe", "C:\\x\\uv.exe", "uv"),
        ("uppercase extension", "UV.EXE", "UV"),
        ("mixed-case extension", "C:\\x\\Python.Exe", "Python"),
        ("Windows bat", "C:\\x\\run.BAT", "run"),
        ("mixed separators", "C:/tools\\bin/pytest.exe", "pytest"),
        ("bare Unix program", "pytest", "pytest"),
        ("Unix relative path", ".venv/bin/pytest", "pytest"),
        ("version suffix", "python3.12", "python3.12"),
        ("other extension", "scripts/tool.sh", "tool.sh"),
        ("Unix absolute path", "/usr/bin/env", "env"),
        ("empty stem", ".exe", ".exe"),
    ];
    for (case, word, expected) in rows {
        assert_eq!(program_base_name(word), expected, "{case}");
    }
}
