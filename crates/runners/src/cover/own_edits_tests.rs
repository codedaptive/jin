use super::absence::Absence;
use super::own_edits::own_edits;

/// A row: its name, the dirty paths, the absent paths, the hidden edits, and the expected own edits.
type Row = (
    &'static str,
    &'static [&'static str],
    &'static [(&'static str, Absence)],
    &'static [&'static str],
    &'static [&'static str],
);

#[test]
fn own_edits_drops_left_out_paths_and_adds_hidden_ones() {
    let rows: [Row; 11] = [
        ("nothing dirty", &[], &[("o.txt", Absence::LeftOut)], &[], &[]),
        ("a dirty path left out", &["o.txt"], &[("o.txt", Absence::LeftOut)], &[], &[]),
        ("a dirty path deleted", &["d.txt"], &[("d.txt", Absence::Deleted)], &[], &["d.txt"]),
        ("a deleted path git status does not show", &[], &[("d.txt", Absence::Deleted)], &[], &[]),
        ("a dirty path not absent", &["k.txt"], &[("o.txt", Absence::LeftOut)], &[], &["k.txt"]),
        ("a hidden path left out", &["o.txt"], &[("o.txt", Absence::LeftOut)], &["o.txt"], &["o.txt"]),
        ("a hidden path git status does not show", &[], &[], &["b.txt"], &["b.txt"]),
        ("a hidden path already dirty", &["k.txt"], &[], &["k.txt"], &["k.txt"]),
        ("a hidden path also deleted", &[], &[("d.txt", Absence::Deleted)], &["d.txt"], &["d.txt"]),
        (
            "mixed, order kept",
            &["z.txt", "o.txt", "d.txt", "a.txt"],
            &[("d.txt", Absence::Deleted), ("o.txt", Absence::LeftOut)],
            &[],
            &["z.txt", "d.txt", "a.txt"],
        ),
        (
            "mixed with an unshown deletion and hidden edits",
            &["z.txt", "o.txt"],
            &[("e.txt", Absence::Deleted), ("o.txt", Absence::LeftOut), ("p.txt", Absence::LeftOut)],
            &["p.txt", "b.txt"],
            &["z.txt", "p.txt", "b.txt"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, dirty, absent, hidden, expected) in rows {
        let dirty: Vec<String> = dirty.iter().map(|path| (*path).to_owned()).collect();
        let absent: Vec<(String, Absence)> = absent.iter().map(|(path, why)| ((*path).to_owned(), *why)).collect();
        let hidden: Vec<String> = hidden.iter().map(|path| (*path).to_owned()).collect();
        let got = own_edits(&dirty, &absent, &hidden);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
