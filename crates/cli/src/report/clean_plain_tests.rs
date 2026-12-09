use super::clean_plain;
use receipts::{SweepFailure, Swept};

const AGAIN: &str = "1 path in the store could not be removed or listed; run ccjin clean again";
const DENIED: &str = "Permission denied (os error 13)";

/// One case: the removed paths, the failures as (path, why), the age, the next step and the whole answer.
type Row<'a> = (&'a [&'a str], &'a [(&'a str, &'a str)], u64, &'a str, &'a str);

#[test]
fn wo_cli_77b_clean_plain() {
    let rows: &[Row] = &[
        (
            &[".jin/logs/0123456789abcdef.log", ".jin/moved-results/1700000000000/results.xml"],
            &[],
            2_592_000_000,
            "ccjin run",
            "removed .jin/logs/0123456789abcdef.log\nremoved .jin/moved-results/1700000000000/results.xml\n\
             ccjin clean: removed 1 log and 1 moved results file older than 30d; receipts are kept\nnext: ccjin run\n",
        ),
        (
            &[".jin/logs/0123456789abcdef.log", ".jin/logs/fedcba9876543210.log"],
            &[],
            5_400_000,
            "ccjin run",
            "removed .jin/logs/0123456789abcdef.log\nremoved .jin/logs/fedcba9876543210.log\n\
             ccjin clean: removed 2 logs and 0 moved results files older than 90m; receipts are kept\nnext: ccjin run\n",
        ),
        (
            &[".jin/moved-results/1/a.xml", ".jin/moved-results/1/b.xml"],
            &[],
            3_600_000,
            "ccjin run",
            "removed .jin/moved-results/1/a.xml\nremoved .jin/moved-results/1/b.xml\n\
             ccjin clean: removed 0 logs and 2 moved results files older than 1h; receipts are kept\nnext: ccjin run\n",
        ),
        (&[], &[], 45_000, "ccjin run", "ccjin clean: nothing in the store was older than 45s; receipts are kept\nnext: ccjin run\n"),
        (
            &[".jin/logs/0123456789abcdef.log"],
            &[(".jin/moved-results/1/results.xml", DENIED)],
            2_592_000_000,
            AGAIN,
            "removed .jin/logs/0123456789abcdef.log\n\
             failed .jin/moved-results/1/results.xml: Permission denied (os error 13)\n\
             ccjin clean: removed 1 log and 0 moved results files older than 30d; receipts are kept\n\
             next: 1 path in the store could not be removed or listed; run ccjin clean again\n",
        ),
        (
            &[],
            &[(".jin/logs", DENIED)],
            2_592_000_000,
            AGAIN,
            "failed .jin/logs: Permission denied (os error 13)\n\
             ccjin clean: removed 0 logs and 0 moved results files older than 30d; receipts are kept\n\
             next: 1 path in the store could not be removed or listed; run ccjin clean again\n",
        ),
    ];
    for (removed, failed, age, next, expected) in rows {
        let swept = Swept {
            removed: removed.iter().map(|p| (*p).to_owned()).collect(),
            failed: failed.iter().map(|(path, why)| SweepFailure { path: (*path).to_owned(), why: (*why).to_owned() }).collect(),
        };
        assert_eq!(clean_plain(&swept, *age, next), *expected, "{swept:?} {age}");
    }
}
