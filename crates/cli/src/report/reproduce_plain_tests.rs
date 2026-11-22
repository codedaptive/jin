use super::{reproduce_plain, CheckReport, PastNumber, ReproduceReport, Verdict};
use receipts::{Number, Repeated, Verdict as R};

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.to_string(), value, unit: unit.to_string() }
}

fn check(receipt_file: Option<&str>) -> CheckReport {
    CheckReport {
        id: "speed".to_string(),
        kind: "measure".to_string(),
        verdict: Verdict::Receipt(R::Proven),
        receipt: Some("1111222233334444".to_string()),
        receipt_file: receipt_file.map(String::from),
        numbers: vec![number("speed", 50.0, "ops")],
        ..CheckReport::default()
    }
}

fn report(repeats: Repeated, tolerance: f64, agreed: bool) -> ReproduceReport {
    ReproduceReport {
        check: check(Some("validation/tensile/speed/1111222233334444.json")),
        repeats,
        tolerance,
        agreed,
        past: Vec::new(),
        cannot: None,
        unkept: None,
    }
}

fn first_receipt() -> Repeated {
    Repeated::Receipt("aaaabbbbccccdddd".to_string())
}

const CHECK_LINES: &str = "speed  measure  proven  on this code  receipt 1111222233334444\n  numbers: speed=50 ops\n  \
                           receipt: validation/tensile/speed/1111222233334444.json\n";

#[test]
fn reproduce_plain_writes_the_check_then_the_comparison_then_next() {
    let past = ReproduceReport {
        past: vec![
            PastNumber { first: number("speed", 100.0, "ops"), second: Some(number("speed", 50.0, "ops")) },
            PastNumber { first: number("count", 3.0, ""), second: None },
        ],
        ..report(first_receipt(), 0.1, false)
    };
    let cannot = ReproduceReport {
        check: check(None),
        cannot: Some("the commit's covered code differs from the receipt's".to_string()),
        ..report(first_receipt(), 0.1, false)
    };
    let unkept = ReproduceReport {
        check: check(None),
        past: vec![PastNumber { first: number("speed", 100.0, "ops"), second: Some(number("speed", 50.0, "ops")) }],
        unkept: Some("the code it ran is not this folder's code now".to_string()),
        ..report(first_receipt(), 0.1, false)
    };
    let rows = [
        (
            "a receipt reproduced",
            report(first_receipt(), 0.6, true),
            format!("{CHECK_LINES}reproduced receipt aaaabbbbccccdddd within 60%\nnext: N\n"),
        ),
        (
            "a tolerance of 7% reads as written",
            report(first_receipt(), 0.07, true),
            format!("{CHECK_LINES}reproduced receipt aaaabbbbccccdddd within 7%\nnext: N\n"),
        ),
        (
            "a receipt not reproduced, one number missing",
            past,
            format!(
                "{CHECK_LINES}  past the tolerance: speed 100 ops then 50 ops\n  past the tolerance: count 3 then not \
                 printed\ndid not reproduce receipt aaaabbbbccccdddd within 10%\nnext: N\n"
            ),
        ),
        (
            "a claim with a unit reproduced",
            report(Repeated::Claim(number("speed", 100.0, "ops")), 0.025, true),
            format!("{CHECK_LINES}reproduced the claim speed=100 ops within 2.5%\nnext: N\n"),
        ),
        (
            "a claim with no unit not reproduced",
            report(Repeated::Claim(number("count", 3.0, "")), 0.1, false),
            format!("{CHECK_LINES}did not reproduce the claim count=3 within 10%\nnext: N\n"),
        ),
        (
            "a receipt that cannot be reproduced",
            cannot,
            "speed  measure  proven  on this code  receipt 1111222233334444\n  numbers: speed=50 ops\n  cannot \
             reproduce: the commit's covered code differs from the receipt's\ncannot reproduce receipt \
             aaaabbbbccccdddd from its commit\nnext: N\n"
                .to_string(),
        ),
        (
            "a receipt run on other code, not kept",
            unkept,
            "speed  measure  proven  on this code  receipt 1111222233334444\n  numbers: speed=50 ops\n  past the \
             tolerance: speed 100 ops then 50 ops\n  receipt not kept: the code it ran is not this folder's code now\n\
             did not reproduce receipt aaaabbbbccccdddd within 10%\nnext: N\n"
                .to_string(),
        ),
    ];
    for (name, r, want) in rows {
        assert_eq!(reproduce_plain(&r, "N"), want, "row: {name}");
    }
}
