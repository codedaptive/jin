use cjin_report::Report;
use cjin_store::Receipt;

pub(crate) fn report_holds(id: &str, level: &str, receipt: &Receipt, report: &mut Report) -> String {
    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
    let count = receipt.tests.len();
    let tests = if count == 1 { "1 test".into() } else { format!("{count} tests") };
    report.receipts.push(format!("{id} {level}: receipt {} holds ({stands}, {tests}).", &receipt.id()[..12]));
    report.held += count;
    tests
}
