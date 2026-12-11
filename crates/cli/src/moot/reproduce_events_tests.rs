use super::{reproduce_events, MootEvent};
use crate::report::{CheckReport, PastNumber, ReproduceReport, Verdict};
use receipts::{Number, Repeated, Verdict as R};

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.into(), value, unit: unit.into() }
}

fn past(first: Number, second: Option<Number>) -> PastNumber {
    PastNumber { first, second }
}

fn report(agreed: bool, first_verdict: Option<R>, past: Vec<PastNumber>) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport {
            id: "speed".into(),
            level: Some("bench".into()),
            verdict: Verdict::Receipt(R::Proven),
            ..CheckReport::default()
        },
        repeats: Repeated::Receipt("aaaabbbbccccdddd".into()),
        tolerance: 0.1,
        agreed,
        past,
        cannot: None,
        first_verdict,
    }
}

fn claimed(past: Vec<PastNumber>) -> ReproduceReport {
    ReproduceReport { repeats: Repeated::Claim(number("speed", 120.0, "ops")), ..report(false, None, past) }
}

#[test]
fn reproduce_events_say_what_did_not_reproduce() {
    let speed = || past(number("speed", 100.0, "ops"), Some(number("speed", 50.0, "ops")));
    let broken = ReproduceReport {
        check: CheckReport {
            verdict: Verdict::Receipt(R::Broken),
            reason: Some("oom".into()),
            ..report(false, None, vec![]).check
        },
        ..report(false, Some(R::Proven), vec![speed()])
    };
    let rows: Vec<(&str, ReproduceReport, Vec<&str>)> = vec![
        ("agreed", report(true, Some(R::Proven), vec![]), vec![]),
        (
            "refused",
            ReproduceReport { cannot: Some("its commit is gone".into()), ..report(false, Some(R::Proven), vec![]) },
            vec![],
        ),
        (
            "both verdicts",
            report(false, Some(R::Failed), vec![]),
            vec!["did not reproduce: receipt aaaabbbbccccdddd was failed, the rerun proven"],
        ),
        (
            "numbers, with a unit and without, and none printed",
            report(false, None, vec![speed(), past(number("lat", 2.5, ""), None)]),
            vec!["did not reproduce: speed was 100 ops, the rerun printed 50 ops; lat was 2.5, the rerun printed \
                  none"],
        ),
        (
            "the rerun's own events first",
            broken,
            vec![
                "broken: oom",
                "did not reproduce: receipt aaaabbbbccccdddd was proven, the rerun broken; speed was 100 ops, \
                 the rerun printed 50 ops",
            ],
        ),
        (
            "a claim and the value the run printed",
            claimed(vec![past(number("speed", 120.0, "ops"), Some(number("speed", 80.5, "ops")))]),
            vec!["did not reproduce: claim speed=120, the run printed 80.5 ops"],
        ),
        (
            "a claim the run printed none for",
            claimed(vec![]),
            vec!["did not reproduce: claim speed=120, the run printed none"],
        ),
    ];
    for (name, r, whats) in rows {
        let expected: Vec<MootEvent> = whats
            .into_iter()
            .map(|what| MootEvent { check: "speed".into(), level: Some("bench".into()), what: what.into() })
            .collect();
        assert_eq!(reproduce_events(&r), expected, "row: {name}");
    }
}
