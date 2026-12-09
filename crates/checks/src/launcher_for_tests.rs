use crate::launcher_for;

#[test]
fn each_launcher_is_found_by_its_exact_program_name() {
    // Spec s10's seven launchers, each with the subcommand that starts a program: `x` for bun, `run` for the rest.
    let rows = [
        ("yarn", Some(("yarn", "run"))),
        ("bun", Some(("bun", "x"))),
        ("poetry", Some(("poetry", "run"))),
        ("pipenv", Some(("pipenv", "run"))),
        ("pdm", Some(("pdm", "run"))),
        ("hatch", Some(("hatch", "run"))),
        ("rye", Some(("rye", "run"))),
        ("pytest", None),
        ("", None),
        ("bunx", None),
        ("Poetry", None),
        ("/usr/bin/poetry", None),
    ];
    for (program, expected) in rows {
        let found = launcher_for(program).map(|row| (row.program, row.subcommand));
        assert_eq!(found, expected, "{program:?}");
    }
}
