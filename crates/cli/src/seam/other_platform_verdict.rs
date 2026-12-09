//! other_platform_verdict: another named platform's receipt that makes a check's verdict over this machine's (spec s8).
use receipts::{whole_check_receipt, Answer, CheckRules, Narrowing, Receipt, Standing};

/// The receipt from another platform the check names that the whole check stands on (`whole_check_receipt`, under
/// `rules` and `narrowing`) once `own`, the receipt of this machine's that answers the check or that its run just
/// wrote, stands for this platform in `standing`; `None` when `own` decides, or nothing does. So a `failed` newest
/// attempt of a named platform makes the check failed beside any other verdict of this machine's; else a `flaky` one
/// does where flaky does not count; where `own` has that verdict too, the latest-started decides. A platform in
/// `standing.dispute` takes no part. With no `own`, the other platforms decide alone. Whether `own` leaves a named
/// platform owed is not asked here: the caller says so (`reply_with_receipt`). Without `here` `standing.others` is
/// empty, so it is always `None`.
pub(super) fn other_platform_verdict(
    standing: &Standing,
    own: Option<&Receipt>,
    rules: &CheckRules,
    narrowing: &Narrowing,
) -> Option<Answer> {
    let own = own.map(|receipt| Answer { receipt: receipt.clone(), in_directory: true });
    let stood = Standing {
        answer: own.clone(),
        receipt: own.clone(),
        counts: own.is_some(),
        missing_platforms: Vec::new(),
        ..standing.clone()
    };
    whole_check_receipt(&stood, rules, narrowing)
        .filter(|whole| own.as_ref().is_none_or(|own| own.receipt.id != whole.receipt.id))
        .cloned()
}
