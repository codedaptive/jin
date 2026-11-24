use crate::receipt::StoredReceipt;
use crate::receipt::Verdict::{Failed, Hung, Proven};
use crate::signature::SignatureStatus::{Unsigned, Valid};

use super::{
    fixture_base, fixture_key, fixture_reach, fixture_receipt, fixture_stored as at, signed_standing_for_key,
    CheckRules, Narrowing,
};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn signed_standing_for_key_rows() {
    // An id starting with `s` is validly signed; any other is unsigned.
    let signature = |stored: &StoredReceipt| if stored.receipt.id.starts_with('s') { Valid } else { Unsigned };
    let narrowing = Narrowing {
        here: None,
        max_age_ms: None,
        now_ms: 100,
        reach_ok: false,
        build: None,
        require_signature: false,
    };
    // Each row: case, receipts, require_signed, expected (answer, receipt, age, counts, signature).
    let rows = [
        ("not required: as standing_for_key, the standing receipt's signature",
            vec![at("s1", LINUX, 10, Proven), at("u2", MAC, 20, Hung)], false,
            (Some("s1"), Some("s1"), Some(90), true, Some(Valid))),
        ("not required: an unsigned pass answers", vec![at("u1", LINUX, 10, Proven)], false,
            (Some("u1"), Some("u1"), Some(90), true, Some(Unsigned))),
        ("not required: a failure beside another platform's dispute stands",
            vec![at("s1", LINUX, 10, Proven), at("s2", LINUX, 40, Failed), at("s3", MAC, 30, Failed)], false,
            (Some("s3"), Some("s3"), Some(70), true, Some(Valid))),
        ("required: a valid older pass stands over a newer unsigned failure",
            vec![at("s1", LINUX, 10, Proven), at("u2", LINUX, 20, Failed)], true,
            (Some("s1"), Some("s1"), Some(90), true, Some(Valid))),
        ("required: an unsigned failure elsewhere does not dispute a signed pass",
            vec![at("s1", LINUX, 10, Proven), at("u2", MAC, 20, Failed)], true,
            (Some("s1"), Some("s1"), Some(90), true, Some(Valid))),
        ("required: only unsigned is shown and does not count", vec![at("u1", LINUX, 10, Proven)], true,
            (None, Some("u1"), Some(90), false, Some(Unsigned))),
        ("required: no receipts", vec![], true, (None, None, None, false, None)),
        ("not required: no receipts", vec![], false, (None, None, None, false, None)),
    ];
    for (case, stored, require_signed, expected) in rows {
        let got = signed_standing_for_key(
            &stored,
            &fixture_key(),
            &CheckRules::default(),
            &narrowing,
            &signature,
            require_signed,
        );
        let id = |answer: Option<super::Answer>| answer.map(|answer| answer.receipt.id);
        let seen = (id(got.standing.answer), id(got.standing.receipt), got.standing.age_ms, got.standing.counts);
        let (answer, receipt, age, counts, status) = expected;
        assert_eq!(seen, (answer.map(String::from), receipt.map(String::from), age, counts), "{case}");
        assert_eq!(got.signature, status, "{case}");
    }
}

#[test]
fn signed_standing_for_key_under_reach_ok_counts_only_a_signed_reach_receipt() {
    let signature = |stored: &StoredReceipt| if stored.receipt.id.starts_with('s') { Valid } else { Unsigned };
    let narrowing = Narrowing {
        here: None,
        max_age_ms: None,
        now_ms: 100,
        reach_ok: true,
        build: None,
        require_signature: false,
    };
    let base = fixture_base(fixture_receipt("base", LINUX, 5, Proven));
    // Each row: case, a sound reach receipt alone, expected (answer, receipt, age, counts, signature); signed required.
    let rows = [
        ("an unsigned reach receipt is shown and does not count", fixture_reach("u1", LINUX, 10, Proven, base.clone()),
            (None, Some("u1"), Some(90), false, Some(Unsigned))),
        ("a validly signed reach receipt counts", fixture_reach("s1", LINUX, 10, Proven, base),
            (Some("s1"), Some("s1"), Some(90), true, Some(Valid))),
    ];
    let wrong: Vec<&str> = rows
        .iter()
        .filter(|(_, stored, (answer, receipt, age, counts, status))| {
            let got = signed_standing_for_key(
                std::slice::from_ref(stored),
                &fixture_key(),
                &CheckRules::default(),
                &narrowing,
                &signature,
                true,
            );
            let id = |answer: Option<super::Answer>| answer.map(|answer| answer.receipt.id);
            let seen = (id(got.standing.answer), id(got.standing.receipt), got.standing.age_ms, got.standing.counts);
            seen != (answer.map(String::from), receipt.map(String::from), *age, *counts) || got.signature != *status
        })
        .map(|(case, ..)| *case)
        .collect();
    assert!(wrong.is_empty(), "rows with the wrong standing: {wrong:?}");
}
