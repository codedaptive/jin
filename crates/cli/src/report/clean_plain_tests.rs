use super::clean_plain;

#[test]
fn wo_cli_77b_clean_plain() {
    let rows: &[(&[&str], u64, &str)] = &[
        (
            &[".jin/logs/0123456789abcdef.log", ".jin/moved-results/1700000000000/results.xml"],
            2_592_000_000,
            "removed .jin/logs/0123456789abcdef.log\nremoved .jin/moved-results/1700000000000/results.xml\n\
             ccjin clean: removed 1 log and 1 moved results file older than 30d; receipts are kept\nnext: ccjin run\n",
        ),
        (
            &[".jin/logs/0123456789abcdef.log", ".jin/logs/fedcba9876543210.log"],
            5_400_000,
            "removed .jin/logs/0123456789abcdef.log\nremoved .jin/logs/fedcba9876543210.log\n\
             ccjin clean: removed 2 logs and 0 moved results files older than 90m; receipts are kept\nnext: ccjin run\n",
        ),
        (
            &[".jin/moved-results/1/a.xml", ".jin/moved-results/1/b.xml"],
            3_600_000,
            "removed .jin/moved-results/1/a.xml\nremoved .jin/moved-results/1/b.xml\n\
             ccjin clean: removed 0 logs and 2 moved results files older than 1h; receipts are kept\nnext: ccjin run\n",
        ),
        (&[], 45_000, "ccjin clean: nothing in the store was older than 45s; receipts are kept\nnext: ccjin run\n"),
    ];
    for (removed, age, expected) in rows {
        let removed: Vec<String> = removed.iter().map(|p| (*p).to_owned()).collect();
        assert_eq!(clean_plain(&removed, *age), *expected, "{removed:?} {age}");
    }
}
