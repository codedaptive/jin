// codechi:test zut
use crate::stop_finding::stop_finding;
use cjin_report::Report;

#[test]
fn only_an_unprefixed_stop_becomes_a_finding() {
    let stop = "git ended because Jin was told to stop";
    let ting = "ting:git ended because Jin was told to stop";
    for (input, expected, findings, unknown) in [
        (Err(stop), Ok(()), vec![stop], true),
        (Err(ting), Err(ting), vec![], false),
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
