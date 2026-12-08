use std::path::PathBuf;

use crate::directory::test_receipt;
use crate::receipt::{FullReceipt, Number, Repeated, ReproducesPart, Verdict};

use super::{scrub_full_receipt, ScrubContext};

fn ctx() -> ScrubContext {
    ScrubContext { repo_root: PathBuf::from("/work/repo"), host_name: "buildbox-7".into(), env_values: vec![] }
}

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.into(), value, unit: unit.into() }
}

/// A full receipt whose reason, numbers and `repeats` are as given.
fn full(reason: &str, numbers: Vec<Number>, repeats: Repeated) -> FullReceipt {
    let mut receipt = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]).0.receipt;
    receipt.outcome.reason = reason.into();
    FullReceipt {
        receipt,
        numbers,
        reproduces: Some(ReproducesPart { repeats, tolerance: 0.1, agreed: true }),
        replaces: vec![],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    }
}

#[test]
fn the_receipt_each_name_and_unit_and_the_skipped_names_are_scrubbed_and_values_stay() {
    let rows = [
        (
            "numbers and a claim",
            full(
                "ran on buildbox-7",
                vec![number("rss on buildbox-7", 300.0, "/work/repo/units/MiB")],
                Repeated::Claim(number("/Users/someone/bench", 12.5, "buildbox-7 ms")),
            ),
            full(
                "ran on [host]",
                vec![number("rss on [host]", 300.0, "units/MiB")],
                Repeated::Claim(number("[path]", 12.5, "[host] ms")),
            ),
        ),
        (
            "a repeated receipt's id",
            full("done", vec![], Repeated::Receipt("0123456789abcdef".into())),
            full("done", vec![], Repeated::Receipt("0123456789abcdef".into())),
        ),
        (
            "skipped names, as scrub_test_name scrubs them",
            FullReceipt {
                skipped_tests: vec!["t::slow".into(), "token=ghp_16C7e42F292c6912E7710c838347Ae178B4a".into()],
                ..full("done", vec![], Repeated::Receipt("0123456789abcdef".into()))
            },
            // printf '%s' 'token=ghp_16C7e42F292c6912E7710c838347Ae178B4a' | shasum -a 256
            FullReceipt {
                skipped_tests: vec!["t::slow".into(), "secret-d444f7a93c01db1a".into()],
                ..full("done", vec![], Repeated::Receipt("0123456789abcdef".into()))
            },
        ),
    ];
    for (case, input, expected) in rows {
        assert_eq!(scrub_full_receipt(input, &ctx()), expected, "{case}");
    }
}
