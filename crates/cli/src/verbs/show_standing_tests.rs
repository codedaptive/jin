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
    // name, verdict, for_check, disputed, owed (linux-x86_64 and freebsd-x86_64), code, step
    let rows = [
        ("proven", Verdict::Proven, true, false, false, 0, None),
        ("failed", Verdict::Failed, true, false, false, 1, None),
        ("hung", Verdict::Hung, true, false, false, 5, None),
        ("broken", Verdict::Broken, true, false, false, 5, None),
        ("not available", Verdict::NotAvailable, true, false, false, 3, None),
        ("no tests", Verdict::NoTests, true, false, false, 4, None),
        ("disputed", Verdict::Proven, true, true, false, 5, settle()),
        ("failed by id", Verdict::Failed, false, false, false, 1, None),
        ("hung by id", Verdict::Hung, false, false, false, 5, None),
        ("broken by id", Verdict::Broken, false, false, false, 5, None),
        ("not available by id", Verdict::NotAvailable, false, false, false, 3, None),
        ("no tests by id", Verdict::NoTests, false, false, false, 4, None),
        ("owed, proven by check", Verdict::Proven, true, false, true, 6, owed_step),
        ("owed, failed by check", Verdict::Failed, true, false, true, 1, None),
        ("owed, disputed", Verdict::Proven, true, true, true, 5, settle()),
    ];
    for (name, verdict, for_check, disputed, owed, code, step) in rows {
        let owed = if owed { vec!["linux-x86_64".to_string(), "freebsd-x86_64".to_string()] } else { vec![] };
        let mut shown = Shown { receipt: show_fixture(true), folder: None, log: None, tests: None, for_check, disputed, owed, fresh_age_ms: None, dispute: None, disputed_tests: vec![] };
        shown.receipt.outcome.verdict = verdict;
        let (status, got) = show_standing(&shown);
        assert_eq!((status as u8, got), (code, step), "{name}");
    }
}
