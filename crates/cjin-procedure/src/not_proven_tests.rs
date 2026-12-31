use crate::no_receipt::NO_RECEIPT;
use crate::not_proven::not_proven;
use cjin_report::{Report, StopKind};

#[test]
fn first_missing_node_stops_and_later_nodes_keep_their_order() {
    let mut report = Report::default();
    not_proven(&mut report, "zone:b", "zut", NO_RECEIPT, "prove --level zut");
    not_proven(&mut report, "zone:a", "zit", NO_RECEIPT, "prove --level zit");
    not_proven(&mut report, "repo", "rit", NO_RECEIPT, "prove --level rit");

    assert!(report.stop_kind.contains(&StopKind::NotProven));
    let stop = report.stop_line.as_deref().unwrap();
    assert!(stop.starts_with("not proven: zone:b zut") && stop.ends_with("prove --level zut"));
    assert_eq!(report.findings.len(), 2);
    assert!(report.findings[0].starts_with("not proven: zone:a zit") && report.findings[0].ends_with("prove --level zit"));
    assert!(report.findings[1].starts_with("not proven: repo rit") && report.findings[1].ends_with("prove --level rit"));
}
