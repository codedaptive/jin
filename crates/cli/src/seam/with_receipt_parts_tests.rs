use super::with_receipt_parts::with_receipt_parts;
use crate::report::CheckReport;
use receipts::{FullReceipt, Number};
use std::cell::RefCell;

/// A row: its name, the receipt id the report names, whether the read gives a full receipt, the report wanted and
/// the ids the read was asked for.
type Row = (&'static str, Option<&'static str>, bool, CheckReport, Vec<String>);

fn report(receipt: Option<&str>) -> CheckReport {
    CheckReport { id: "unit".into(), receipt: receipt.map(Into::into), ..CheckReport::default() }
}

fn number() -> Number {
    Number { name: "wall".into(), value: 1.5, unit: "s".into() }
}

#[test]
fn with_receipt_parts_takes_the_full_receipts_parts() {
    let rows: [Row; 3] = [
        (
            "a named receipt that reads gives its replaces, settles and numbers",
            Some("0123456789abcdef"),
            true,
            CheckReport {
                replaces: vec!["aaaaaaaaaaaaaaaa".into(), "bbbbbbbbbbbbbbbb".into()],
                settles: vec!["bbbbbbbbbbbbbbbb".into()],
                numbers: vec![number()],
                ..report(Some("0123456789abcdef"))
            },
            vec!["0123456789abcdef".into()],
        ),
        (
            "a named receipt that does not read leaves the report",
            Some("0123456789abcdef"),
            false,
            report(Some("0123456789abcdef")),
            vec!["0123456789abcdef".into()],
        ),
        ("no receipt named: the read is not asked", None, true, report(None), vec![]),
    ];
    for (name, receipt, reads, want, want_asked) in rows {
        let asked = RefCell::new(Vec::<String>::new());
        let full = |id: &str| {
            asked.borrow_mut().push(id.into());
            reads.then(|| FullReceipt {
                replaces: vec!["aaaaaaaaaaaaaaaa".into(), "bbbbbbbbbbbbbbbb".into()],
                settles: vec!["bbbbbbbbbbbbbbbb".into()],
                numbers: vec![number()],
                ..FullReceipt::default()
            })
        };
        assert_eq!(with_receipt_parts(report(receipt), &full), want, "{name}");
        assert_eq!(asked.into_inner(), want_asked, "{name}: ids asked");
    }
}
