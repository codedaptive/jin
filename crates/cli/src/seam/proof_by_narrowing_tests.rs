use std::collections::BTreeMap;

use receipts::{
    standing_for_key, CheckProof, CheckRules, CommitProof, Here, LocalProof, Narrowing, ReceiptKey, Standing,
};

use super::proof_by_narrowing::proof_by_narrowing;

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

#[allow(clippy::needless_update)]
fn plain() -> Narrowing {
    Narrowing { here: None, max_age_ms: None, now_ms: 7, ..Default::default() }
}

fn entry(id: &str, code: &str, counts: bool, age_ms: u64) -> (CheckProof, Standing) {
    let key = ReceiptKey { code: code.into(), definition: "d".into() };
    let mut standing = standing_for_key(&[], &key, &CheckRules::default(), &Narrowing::default());
    standing.age_ms = Some(age_ms);
    standing.counts = counts;
    (CheckProof { check: id.into(), key, receipt: None }, standing)
}

fn read(entries: Vec<(CheckProof, Standing)>) -> LocalProof {
    let local = vec![false; entries.len()];
    let (checks, standings) = entries.into_iter().unzip();
    let proof = CommitProof {
        commit: "c0ffee".into(),
        has_check_file: true,
        checks,
        problems: Vec::new(),
        refused: Vec::new(),
    };
    LocalProof { proof, standings, local }
}

fn want(
    (proof, standing): (CheckProof, Standing),
    narrowing: Narrowing,
) -> (CheckProof, Standing, Narrowing) {
    (proof, standing, narrowing)
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).into()).collect()
}

type Row = (&'static str, Vec<(Narrowing, Vec<String>, LocalProof)>, Vec<(CheckProof, Standing, Narrowing)>, [bool; 2]);

#[test]
fn proof_by_narrowing_takes_each_check_from_its_own_group() {
    let base = || read(vec![entry("a", "plain-a", false, 0), entry("b", "plain-b", false, 0)]);
    let mut stored = read(vec![entry("b", "stored-b", true, 2), entry("a", "stored-a", true, 1)]);
    stored.local = vec![true, false];
    let rows: Vec<Row> = vec![
        (
            "group 1 asks a and counts a, not b; group 2 asks b and counts b, not a: each keeps its own group's",
            vec![
                (narrowing("1.80"), ids(&["a"]), read(vec![entry("a", "g1-a", true, 1), entry("b", "g1-b", false, 2)])),
                (narrowing("1.79"), ids(&["b"]), read(vec![entry("b", "g2-b", true, 4), entry("a", "g2-a", false, 3)])),
            ],
            vec![
                want(entry("a", "g1-a", true, 1), narrowing("1.80")),
                want(entry("b", "g2-b", true, 4), narrowing("1.79")),
            ],
            [false, false],
        ),
        (
            "no groups: every check keeps its plain read",
            Vec::new(),
            vec![
                want(entry("a", "plain-a", false, 0), plain()),
                want(entry("b", "plain-b", false, 0), plain()),
            ],
            [false, false],
        ),
        (
            "the local marker follows b in reversed order",
            vec![(narrowing("1.80"), ids(&["b"]), stored)],
            vec![want(entry("a", "plain-a", false, 0), plain()), want(entry("b", "stored-b", true, 2), narrowing("1.80"))],
            [false, true],
        ),
    ];
    for (name, reads, expected, flags) in rows {
        let (got, narrowings) = proof_by_narrowing(base(), &plain(), reads);
        assert_eq!(got.local, flags, "{name}");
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
