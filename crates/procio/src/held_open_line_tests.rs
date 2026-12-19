#[test]
fn held_open_line_formats_sorted_unique_programs() {
    let cases: &[(&[&str], Option<&str>)] = &[
        (&[], None),
        (&["sh"], Some("sh exited with its output held open by a process it left; what came later was not read")),
        (&["sh", "cargo", "sh"], Some("cargo, sh each exited with its output held open by a process it left; what came later was not read")),
    ];
    for (programs, expected) in cases {
        assert_eq!(crate::held_open_line(programs.iter().copied()).as_deref(), *expected, "{programs:?}");
    }
}
