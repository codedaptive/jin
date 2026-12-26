// codechi:test zut
use super::live_counted::live_counted;
use cjin_store::{Counted, Observation, RecordTime::At};
use std::cell::Cell;

#[test]
fn a_cleared_row_is_gone_and_each_output_is_read_once() {
    let old = |outcome: &str| Observation { time: At(10), id: "old".into(), outcome: outcome.into(), cjin: None };
    let new = Observation { time: At(20), id: "new".into(), outcome: "pass".into(), cjin: None };
    let (pass, error) =(old("pass"), old("error"));
    let fault = "store unusable for this call: a prune is running";
    for (case, older, old_output, expected) in [
        ("newest cleared", &pass, Ok(Some("ok".to_string())), Ok(Counted::Kept { kept: vec![&pass], unread: vec![] })),
        ("every row cleared", &pass, Ok(None), Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        ("older damaged", &error, Err("damaged".to_string()), Ok(Counted::Missing(vec![("old".into(), "damaged".into())]))),
        ("store unusable", &error, Err(fault.to_string()), Err(fault.to_string())),
    ] {
        let reads = Cell::new(0);
        let result = live_counted([older, &new], |id| {
            reads.set(reads.get() + 1);
            if id == "old" { old_output.clone() } else { Ok(None) }
        });
        assert_eq!(result, expected, "{case}");
        if expected.is_ok() {
            assert_eq!(reads.get(), 2, "{case}");
        }
    }
}
