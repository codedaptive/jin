use crate::shell_path;

// (case, path, expected word)
type Row<'a> = (&'a str, &'a str, &'a str);

#[test]
fn shell_path_keeps_a_dash_led_path_from_reading_as_an_option() {
    let rows: &[Row] = &[
        ("space", "a b", "'a b'"),
        ("dash", "-x", "./-x"),
        ("dash and space", "-x y", "'./-x y'"),
        ("dash not first", "../-x", "../-x"),
        ("plain", "a", "a"),
    ];
    let mut failures = Vec::new();
    for (name, path, expected) in rows {
        let got = shell_path(path);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
