use super::show_fixture::show_fixture;
use super::show_standing;
use crate::seam::Shown;
use receipts::Verdict;

#[test]
fn show_standing_gives_each_verdicts_code_and_step() {
    let settle = || Some("receipts disagree on this code: ccjin run search-unit --fresh settles it".to_string());
    let owed_step = Some(
        "each platform the check names needs its own receipt: on linux-x86_64 and freebsd-x86_64, run: ccjin run search-unit"
            .to_string(),
    );
    let flaky_step =
        || Some("a test passed only when run again: see ccjin show search-unit; fix it, or count it with --flaky-ok".to_string());
    // name, verdict, for_check, disputed, owed (linux-x86_64 and freebsd-x86_64), flaky counts, code, step
    let rows = [
        ("proven", Verdict::Proven, true, false, false, false, 0, None),
        ("failed", Verdict::Failed, true, false, false, false, 1, None),
        ("hung", Verdict::Hung, true, false, false, false, 5, None),
        ("broken", Verdict::Broken, true, false, false, false, 5, None),
        ("not available", Verdict::NotAvailable, true, false, false, false, 3, None),
        ("no tests", Verdict::NoTests, true, false, false, false, 4, None),
        ("flaky, not counting", Verdict::Flaky, true, false, false, false, 7, flaky_step()),
        ("flaky, counting", Verdict::Flaky, true, false, false, true, 0, None),
        ("disputed", Verdict::Proven, true, true, false, false, 5, settle()),
        ("failed by id", Verdict::Failed, false, false, false, false, 1, None),
        ("hung by id", Verdict::Hung, false, false, false, false, 5, None),
        ("broken by id", Verdict::Broken, false, false, false, false, 5, None),
        ("not available by id", Verdict::NotAvailable, false, false, false, false, 3, None),
        ("no tests by id", Verdict::NoTests, false, false, false, false, 4, None),
        ("flaky by id", Verdict::Flaky, false, false, false, false, 7, flaky_step()),
        ("owed, proven by check", Verdict::Proven, true, false, true, false, 6, owed_step.clone()),
        ("owed, flaky counting", Verdict::Flaky, true, false, true, true, 6, owed_step),
        ("owed, flaky not counting", Verdict::Flaky, true, false, true, false, 7, flaky_step()),
        ("owed, failed by check", Verdict::Failed, true, false, true, false, 1, None),
        ("owed, disputed", Verdict::Proven, true, true, true, false, 5, settle()),
    ];
    for (name, verdict, for_check, disputed, owed, flaky_counts, code, step) in rows {
        let owed = if owed { vec!["linux-x86_64".to_string(), "freebsd-x86_64".to_string()] } else { vec![] };
        let mut shown = Shown { receipt: show_fixture(true), for_check, disputed, owed, flaky_counts, ..Shown::default() };
        shown.receipt.outcome.verdict = verdict;
        let (status, got) = show_standing(&shown);
        assert_eq!((status as u8, got), (code, step), "{name}");
    }
    let mut spaced = Shown { receipt: show_fixture(true), for_check: true, disputed: true, ..Shown::default() };
    spaced.receipt.check.id = "a b".into();
    let step = Some("receipts disagree on this code: ccjin run 'a b' --fresh settles it".to_string());
    assert_eq!(show_standing(&spaced), (crate::exit::ExitStatus::Broke, step));

    // a flaky ad hoc receipt by id: no selector names an ad hoc check, so the step names the receipt's id
    let mut adhoc =
        Shown { receipt: show_fixture(true), adhoc: vec!["cargo".into(), "test".into()], ..Shown::default() };
    adhoc.receipt.outcome.verdict = Verdict::Flaky;
    let step = Some(
        "a test passed only when run again: see ccjin show 0123456789abcdef; fix it, or count it with --flaky-ok"
            .to_string(),
    );
    assert_eq!(show_standing(&adhoc), (crate::exit::ExitStatus::Flaky, step));
}
