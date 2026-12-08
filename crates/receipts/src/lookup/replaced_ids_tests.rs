use std::collections::BTreeSet;

use crate::receipt::{seal_receipt, seal_receipt_built, Verdict};

use super::{fixture_receipt, replaced_ids};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-aarch64";

/// How receipt Y is signed in a row.
#[derive(Clone, Copy)]
enum Signed {
    Valid,
    Unsigned,
    Mismatched,
}

#[test]
fn replaced_ids_names_only_what_a_signed_directory_receipt_of_its_key_and_platform_names() {
    // Each row: receipt Y beside X (linux, started 10, key c0de/ab12, in the directory, naming nothing). Y is
    // (platform, started_ms, code.before, in_directory, names X, signed); the last value is whether X is dropped.
    type Row<'a> = (&'a str, (&'a str, u64, &'a str, bool, bool, Signed), bool);
    let rows: [Row<'_>; 9] = [
        ("named by a newer one, same key and platform", (LINUX, 20, "c0de", true, true, Signed::Valid), true),
        ("named by an older one, same key and platform", (LINUX, 5, "c0de", true, true, Signed::Valid), true),
        ("named by another platform's", (MAC, 20, "c0de", true, true, Signed::Valid), false),
        ("named by another key's", (LINUX, 20, "e1se", true, true, Signed::Valid), false),
        ("named by one in the store only", (LINUX, 20, "c0de", false, true, Signed::Valid), false),
        ("named by an unsigned one", (LINUX, 20, "c0de", true, true, Signed::Unsigned), false),
        ("named by one whose signature does not match", (LINUX, 20, "c0de", true, true, Signed::Mismatched), false),
        ("neither names the other", (LINUX, 20, "c0de", true, false, Signed::Valid), false),
        ("neither names the other, unsigned", (LINUX, 20, "c0de", true, false, Signed::Unsigned), false),
    ];
    let x = seal_receipt(fixture_receipt("", LINUX, 10, Verdict::Proven)).receipt;
    for (case, (platform, started_ms, code, in_directory, names_x, signed), dropped) in rows {
        let mut plain = fixture_receipt("", platform, started_ms, Verdict::Failed);
        plain.code.before = code.into();
        let y = match signed {
            Signed::Unsigned => seal_receipt(plain).receipt,
            Signed::Valid => seal_receipt_built(plain, "build-one").receipt,
            Signed::Mismatched => {
                let mut y = seal_receipt_built(plain, "build-one").receipt;
                y.signature = Some("0".repeat(64));
                y
            }
        };
        let names: Vec<String> = if names_x { vec![x.id.clone()] } else { Vec::new() };
        let none: Vec<String> = Vec::new();
        let skipped = replaced_ids([(&x, true, none.as_slice()), (&y, in_directory, names.as_slice())]);
        let expected: BTreeSet<String> = if dropped { BTreeSet::from([x.id.clone()]) } else { BTreeSet::new() };
        assert_eq!(skipped, expected, "{case}");
    }
}
