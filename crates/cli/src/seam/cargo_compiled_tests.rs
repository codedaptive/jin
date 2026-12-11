use super::cargo_compiled::cargo_compiled;

#[test]
fn cargo_compiled_finds_cargos_compiling_line() {
    // (case, log, expected)
    let rows: [(&str, &str, bool); 8] = [
        ("compiling with folder", "   Compiling core v0.1.0 (/tmp/x)", true),
        ("among other lines", "    Updating index\nCompiling serde v1.0.219\n    Finished `test` profile", true),
        ("fresh", "    Fresh core v0.1.0", false),
        ("checking", "    Checking core v0.1.0", false),
        ("no version", "   Compiling core", false),
        ("version not a number", "   Compiling core vX", false),
        ("not at line start", "error: Compiling core v0.1.0", false),
        ("empty", "", false),
    ];
    for (case, log, expected) in rows {
        assert_eq!(cargo_compiled(log), expected, "{case}");
    }
}
