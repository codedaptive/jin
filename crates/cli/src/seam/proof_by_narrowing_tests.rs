use std::collections::BTreeMap;

use receipts::{
    CheckProof, CommitProof, Here, Narrowing, ReceiptKey, SignatureStatus, SignedProof, SignedStanding, Standing,
};

use super::proof_by_narrowing::proof_by_narrowing;

// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn narrowing(cargo: &str) -> Narrowing {
    let tools = BTreeMap::from([("cargo".to_string(), cargo.to_string())]);
    Narrowing {
        here: Some(Here { platform: "macos-arm64".into(), tools }),
        max_age_ms: None,
        now_ms: 7,
        ..Default::default()
    }
}

// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn plain() -> Narrowing {
    Narrowing { here: None, max_age_ms: None, now_ms: 7, ..Default::default() }
}

/// A check `id` whose key's code is `code`, standing with `counts` at `age_ms`, signed by a trusted key when it counts.
fn entry(id: &str, code: &str, counts: bool, age_ms: u64) -> (CheckProof, SignedStanding) {
    let key = ReceiptKey { code: code.into(), definition: "d".into() };
    let standing = Standing {
        answer: None,
        receipt: None,
        age_ms: Some(age_ms),
        counts,
        missing_platforms: Vec::new(),
        dispute: None,
    };
    let signature = Some(if counts { SignatureStatus::Valid } else { SignatureStatus::Unsigned });
    (CheckProof { check: id.into(), key, receipt: None }, SignedStanding { standing, signature })
}

fn read(entries: Vec<(CheckProof, SignedStanding)>) -> SignedProof {
    let (checks, standings) = entries.into_iter().unzip();
    let proof = CommitProof {
        commit: "c0ffee".into(),
        has_check_file: true,
        checks,
        problems: Vec::new(),
        refused: Vec::new(),
    };
    SignedProof { proof, standings }
}

fn want(
    (proof, standing): (CheckProof, SignedStanding),
    narrowing: Narrowing,
) -> (CheckProof, SignedStanding, Narrowing) {
    (proof, standing, narrowing)
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).into()).collect()
}

/// A case: its name, the reads per group, and per check in the commit's order its proof, standing and narrowing.
type Row = (&'static str, Vec<(Narrowing, Vec<String>, SignedProof)>, Vec<(CheckProof, SignedStanding, Narrowing)>);

#[test]
fn proof_by_narrowing_takes_each_check_from_its_own_group() {
    // The commit's order is a, then b; the plain read counts neither.
    let base = || read(vec![entry("a", "plain-a", false, 0), entry("b", "plain-b", false, 0)]);
    let rows: Vec<Row> = vec![
        (
            "group 1 asks a and counts a, not b; group 2 asks b and counts b, not a: each keeps its own group's",
            vec![
                (narrowing("1.80"), ids(&["a"]), read(vec![entry("a", "g1-a", true, 1), entry("b", "g1-b", false, 2)])),
                // Group 2's read gives its checks in the other order, so a match by position would swap them.
                (narrowing("1.79"), ids(&["b"]), read(vec![entry("b", "g2-b", true, 4), entry("a", "g2-a", false, 3)])),
            ],
            vec![
                want(entry("a", "g1-a", true, 1), narrowing("1.80")),
                want(entry("b", "g2-b", true, 4), narrowing("1.79")),
            ],
        ),
        (
            "no groups: every check keeps its plain read",
            Vec::new(),
            vec![
                want(entry("a", "plain-a", false, 0), plain()),
                want(entry("b", "plain-b", false, 0), plain()),
            ],
        ),
    ];
    for (name, reads, expected) in rows {
        let (got, narrowings) = proof_by_narrowing(base(), &plain(), reads);
        let got: Vec<_> = got
            .proof
            .checks
            .into_iter()
            .zip(got.standings)
            .zip(narrowings)
            .map(|((proof, standing), narrowing)| (proof, standing, narrowing))
            .collect();
        assert_eq!(got, expected, "{name}");
    }
}
