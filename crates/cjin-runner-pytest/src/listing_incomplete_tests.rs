// codechi:test zut
use crate::listing_incomplete::listing_incomplete;
use cjin_cases::ToolFault;
use cjin_runner::MetFault;

#[test]
fn listing_incomplete_keeps_the_cause_and_time() {
    let met = std::time::Instant::now();
    assert_eq!(
        listing_incomplete("python3", "python3 --collect-only sample", "the listing wrote no CJIN_COUNT line", met),
        MetFault {
            fault: ToolFault {
                reason: "listing-incomplete".into(),
                slower_path: "The same command once the runner lists its tests whole".into(),
                paths: vec![],
            },
            cause: "python3: python3 --collect-only sample: the listing wrote no CJIN_COUNT line".into(),
            met,
        }
    );
}
