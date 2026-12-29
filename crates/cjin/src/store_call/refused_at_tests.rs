// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::ReadOnlyRefusal;
use std::time::Instant;

#[test]
fn refused_at_records_only_the_first_refusal() {
    let mut failures = Vec::new();
    for (row, count) in [("no refusal", 0), ("first refusal", 1), ("second refusal", 2)] {
        let result = std::panic::catch_unwind(|| {
            let call = StoreCall::saying(|_| {});
            let before = Instant::now();
            let mut first = None;
            for n in 0..count {
                call.refuse(&ReadOnlyRefusal::new(if n == 0 { "learn_program" } else { "save_inventory" }).to_string());
                if n == 0 {
                    first = call.refused_at();
                }
            }
            let after = Instant::now();
            let actual = call.refused_at();
            if count == 0 {
                assert_eq!(actual, None, "{row}");
            } else {
                let moment = first.expect(row);
                assert!(before <= moment && moment <= after, "{row}: {before:?} <= {moment:?} <= {after:?}");
                assert_eq!(actual, Some(moment), "{row}");
            }
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
