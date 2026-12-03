use super::absence::Absence;
use super::own_edits::own_edits;

/// A row: its name, the dirty paths, the absent paths, and the expected own edits.
type Row = (&'static str, &'static [&'static str], &'static [(&'static str, Absence)], &'static [&'static str]);

#[test]
fn own_edits_drops_only_left_out_paths() {
    let rows: [Row; 5] = [
        ("nothing dirty", &[], &[("o.txt", Absence::LeftOut)], &[]),
        ("a dirty path left out", &["o.txt"], &[("o.txt", Absence::LeftOut)], &[]),
        ("a dirty path deleted", &["d.txt"], &[("d.txt", Absence::Deleted)], &["d.txt"]),
        ("a dirty path not absent", &["k.txt"], &[("o.txt", Absence::LeftOut)], &["k.txt"]),
        (
            "mixed, order kept",
            &["z.txt", "o.txt", "d.txt", "a.txt"],
            &[("d.txt", Absence::Deleted), ("o.txt", Absence::LeftOut)],
            &["z.txt", "d.txt", "a.txt"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, dirty, absent, expected) in rows {
        let dirty: Vec<String> = dirty.iter().map(|path| (*path).to_owned()).collect();
        let absent: Vec<(String, Absence)> = absent.iter().map(|(path, why)| ((*path).to_owned(), *why)).collect();
        let got = own_edits(&dirty, &absent);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
