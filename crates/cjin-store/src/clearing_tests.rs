// codechi:test zut
use crate::{clearing, Observation, Observed, RecordTime, Unusable};

#[test]
fn clearing_checks_even_older_outputs_after_damage() {
    let record = |id: &str, time, outcome: &str| Observation {
        id: id.into(), time: RecordTime::At(time), outcome: outcome.into(), cjin: None,
    };
    let seen = Observed::Read(vec![record("first", 1, "skipped"), record("last", 2, "error")]);
    let failure = Unusable::new("read failed").to_string();
    for (lost, first, expected) in [
        (false, Ok(Some(String::new())), Ok(vec!["first"])),
        (true, Ok(Some(String::new())), Ok(vec![])),
        (false, Err(failure.clone()), Err(failure)),
    ] {
        let result = clearing(&seen, lost, |id| match id {
            "last" => Err("damaged".into()),
            _ => first.clone(),
        });
        assert_eq!(result.map(|rows| rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>()), expected);
    }
}
