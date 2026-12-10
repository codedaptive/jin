use serde_json::{json, Value};

use super::cover_takes_in::cover_takes_in;
use super::show_fixture::show_fixture;

/// One row: its name, the check definition, the code.files paths, and the expected also, starts and pins.
type Row<'a> = (&'a str, Value, &'a [&'a str], [&'a [&'a str]; 3]);

#[test]
fn cover_takes_in_reads_also_starts_and_the_pins_the_cover_took_in() {
    let rows: Vec<Row> = vec![
        ("also array of two", json!({"also": ["../lab/", "../shared/"]}), &[], [&["../lab/", "../shared/"], &[], &[]]),
        ("also absent", json!({"run": "cargo test"}), &[], [&[], &[], &[]]),
        ("starts string", json!({"starts": "scripts/run.sh"}), &[], [&[], &["scripts/run.sh"], &[]]),
        ("starts null", json!({"starts": null}), &[], [&[], &[], &[]]),
        (
            "cargo, every pin taken in, runner order",
            json!({"runner": "cargo"}),
            &["Cargo.lock", "rust-toolchain", "rust-toolchain.toml", "src/lib.rs"],
            [&[], &[], &["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"]],
        ),
        ("cargo, code.files empty", json!({"runner": "cargo"}), &[], [&[], &[], &[]]),
        ("runner absent", json!({"run": "cargo test"}), &["Cargo.lock"], [&[], &[], &[]]),
    ];
    for (name, definition, files, [also, starts, pins]) in rows {
        let mut receipt = show_fixture(true);
        receipt.check.definition = definition;
        receipt.code.files = files.iter().map(|path| ((*path).to_owned(), "d1".to_owned())).collect();
        let owned = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect::<Vec<_>>();
        let expected = [("also", owned(also)), ("starts", owned(starts)), ("pins", owned(pins))];
        assert_eq!(cover_takes_in(&receipt), expected, "row: {name}");
    }
}
