// codechi:test zut
use crate::stop_finding::stop_finding;
use cjin_report::Report;

#[test]
fn a_stop_becomes_a_finding_without_the_ting_prefix() {
    let stop = "git ended because Jin was told to stop";
    for (input, expected, findings, unknown) in [
        (Err(stop), Ok(()), vec![stop], true),
        (Err("ting:git ended because Jin was told to stop"), Ok(()), vec![stop], true),
        (Err("ting:Ting is not installed"), Err("ting:Ting is not installed"), vec![], false),
        (Err("4:git failed"), Err("4:git failed"), vec![], false),
        (Ok(()), Ok(()), vec![], false),
    ] {
        let mut report = Report::default();
        let result = stop_finding(input.map_err(String::from), &mut report);
        assert_eq!(result, expected.map_err(String::from), "{input:?}");
        assert_eq!(report.findings, findings, "{input:?}");
        assert_eq!(report.total_unknown, unknown, "{input:?}");
    }
}
