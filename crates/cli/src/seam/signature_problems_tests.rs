use std::cell::Cell;
use std::collections::BTreeMap;

use checks::{Check, Cover, Kind, Problem};
use receipts::{SignatureError, TrustedKeys};

use super::signature_problems::signature_problems;
use crate::integration::scratch_repo::Scratch;

/// minisign 0.7.9's own legacy vector (its test `verify_det`): a valid signature over `b"test"` by `LEGACY_KEY`.
const LEGACY_KEY: &str = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
const LEGACY_SIGNATURE: &str = "untrusted comment: signature from minisign secret key
RWQf6LRCGA9i59SLOFxz6NxvASXDJeRtuZykwQepbDEGt87ig1BNpWaVWuNrm73YiIiJbq71Wi+dP9eKL8OC351vwIasSSbXxwA=
trusted comment: timestamp:1555779966\tfile:test
QtKMXWyYcwdpZAlPF7tE2ENJkRd1ujvKjlj1m9RtHTBnZPa5WKU5uWRs5GoP5M/VqE81QFuMKI5k/SfNQUaOAA==";

fn check(id: &str, signed: bool) -> Check {
    Check {
        id: id.into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["true".into()],
        kind: Kind::Command,
        runner: None,
        cover: Cover::Repository,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed,
    }
}

fn unsigned(id: &str, file: &str, status: &str) -> Problem {
    Problem {
        file: file.into(),
        line: 1,
        col: 1,
        what: format!("receipt of signed check {id} has no trusted signature: {status}"),
        fix: format!("tn never signs: sign it with minisign under a key in validation/tensile.pub at main, as {file}.minisig"),
    }
}

/// A case: its name, the checks, the key file's text (`None`: the keys cannot be read), the problems and how many
/// times the keys were asked for.
type Row = (&'static str, Vec<Check>, Option<&'static str>, Vec<Problem>, usize);

#[test]
fn signature_problems_names_each_receipt_of_a_signed_check_without_a_trusted_signature() {
    let repo = Scratch::new();
    repo.write("validation/tensile/a/1.json", "test");
    repo.write("validation/tensile/a/1.json.minisig", LEGACY_SIGNATURE);
    repo.write("validation/tensile/a/2.json", "test");
    repo.write("validation/tensile/b/3.json", "test");
    repo.write("validation/tensile/c/4.json", "test");
    let order = || vec![check("b", true), check("c", false), check("a", true)];
    let key_error = SignatureError::KeyFile { line: 2, why: "not base64".into() };
    let rows: Vec<Row> = vec![
        ("no check signed: nothing read", vec![check("c", false)], Some(LEGACY_KEY), Vec::new(), 0),
        (
            "trusted key: the signed receipt passes, each unsigned one of a signed check is named, in check order",
            order(),
            Some(LEGACY_KEY),
            vec![
                unsigned("b", "validation/tensile/b/3.json", "unsigned"),
                unsigned("a", "validation/tensile/a/2.json", "unsigned"),
            ],
            1,
        ),
        (
            "no trusted key: the signed receipt is named as signed by an untrusted key",
            order(),
            Some(""),
            vec![
                unsigned("b", "validation/tensile/b/3.json", "unsigned"),
                unsigned("a", "validation/tensile/a/1.json", "untrusted key"),
                unsigned("a", "validation/tensile/a/2.json", "unsigned"),
            ],
            1,
        ),
        (
            "keys that cannot be read are the one problem",
            order(),
            None,
            vec![Problem {
                file: "validation/tensile.pub".into(),
                line: 2,
                col: 1,
                what: "validation/tensile.pub line 2 is not a public key: not base64".into(),
                fix: "put one minisign public key per line in validation/tensile.pub at main".into(),
            }],
            1,
        ),
    ];
    for (name, checks, key_file, expected, reads) in rows {
        let asked = Cell::new(0);
        let keys = || {
            asked.set(asked.get() + 1);
            key_file.map_or_else(|| Err(key_error.clone()), TrustedKeys::from_key_file)
        };
        assert_eq!(signature_problems(&repo.0, &checks, &keys), expected, "{name}");
        assert_eq!(asked.get(), reads, "{name}: key reads");
    }
}
