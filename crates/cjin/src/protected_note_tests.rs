// codechi:test zut
use super::protected_note::protected_note;

type Row<'a> = (&'a str, Vec<&'a str>, Vec<&'a str>, Vec<&'a str>);

#[test]
fn protected_note_names_each_program_once() {
    let log = "/usr/bin/log";
    let ssh = "/usr/bin/ssh-keygen";
    let rows: [Row; 5] = [
        ("none", vec![], vec![], vec![]),
        ("both runners", vec![log], vec![log], vec![log]),
        ("cargo only", vec![ssh], vec![], vec![ssh]),
        ("python only", vec![], vec![log], vec![log]),
        ("mixed", vec![log, ssh], vec![log], vec![log, ssh]),
    ];
    for (name, cargo, python, named) in rows {
        let owned = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let note = protected_note(owned(&cargo), owned(&python));
        match note {
            None => assert!(named.is_empty(), "{name}"),
            Some(line) => {
                assert!(line.contains("not observed"), "{name}: {line}");
                assert!(!named.is_empty() && named.iter().all(|n| line.matches(n).count() == 1), "{name}: {line}");
            }
        }
    }
}
