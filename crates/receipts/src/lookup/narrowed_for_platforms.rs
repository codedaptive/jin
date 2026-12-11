use std::cmp::Ordering;

use crate::receipt::{key_of, RunScope, StoredReceipt, Verdict};

use super::{admits_where_made, on_here_platform, started_order, Narrowing};

/// The candidates `narrowing` admits for a check naming `platforms` (`CheckRules.platforms`), cloned, in their order:
/// a receipt is kept when `admits_where_made` accepts it and no candidate the narrowing refuses competes with it and
/// started later (`started_order`). Two receipts compete when they share their key (`key_of`), platform and class: a
/// whole run (scope `Whole` or `NoCheckFile`, no reach member, not `not available`: what `answers_whole_run`
/// admits), or a reach run from one base (scope `Reach` with a reach member, not `not available`: what
/// `reach_answer` counts, by base). A receipt of neither class, an only receipt (`only` names) under any scope
/// included, competes with nothing, so it never shadows (spec s13). Even the default narrowing refuses a receipt
/// without a valid build signature.
///
/// Under `outside`, a candidate recorded under another outside state is refused by `narrowing_admits`, so it shadows
/// the older receipts it competes with: the newest governs and answers only where its outside state matches, and an
/// older receipt under the matching state does not answer in its place (spec s8). Under `here`, one from a named other
/// platform is not matched against the outside state (`admits_where_made`). Status and proof pass `outside` as `None`.
/// `caller_env` works the same way: a candidate recorded under other caller's values (`caller_env_matches`) shadows, and
/// a named other platform's is not matched against them.
///
/// A caller applies it before a lookup that takes no narrowing. `answer_on_platform` finds the newest attempt of its
/// kind on each platform first; `newest_counting` and `reach_answer` take the newest across the platforms that remain.
/// The shadowing is per key, platform and class, so a refused newest attempt leaves nothing of its kind on its platform
/// for them, and an older admitted receipt is not reached (spec s7, the newest attempt stands). Given these candidates,
/// `dispute_for_check` counts only receipts no later refused receipt shadows.
///
/// Under `here`, a candidate is dropped before any is judged unless it is from this platform or from another platform
/// `platforms` names (`on_here_platform`); a dropped one neither answers nor shadows. One on this platform whose tools
/// do not match (`mismatch_of`) is refused, so it shadows the older receipts it competes with (spec s8, the newest
/// attempt governs). One from a named other platform is judged as recorded (`admits_where_made`): only its signature
/// (and a reach receipt's base's) is checked, not its build, tools, outside state or
/// caller's values, since its tools and outside inputs cannot be read here; it shadows only within its own platform.
/// The result is final for `here`: callers need no
/// further filter. `max_age_ms` is not read, nor is `reach_ok`: a refused reach receipt does not shadow a whole run in
/// this function, since each lookup it feeds counts one class, while `standing_for_key` under `reach_ok` counts both
/// classes on a platform, so there a refused reach attempt shadows a whole one.
pub fn narrowed_for_platforms(
    candidates: &[StoredReceipt],
    narrowing: &Narrowing,
    platforms: &[String],
) -> Vec<StoredReceipt> {
    // Each candidate is judged once, since judging may verify a signature.
    let judged: Vec<(&StoredReceipt, bool)> = candidates
        .iter()
        .filter(|stored| on_here_platform(&stored.receipt, narrowing, platforms))
        .map(|stored| (stored, admits_where_made(&stored.receipt, narrowing)))
        .collect();
    let refused: Vec<&StoredReceipt> =
        judged.iter().filter(|(_, admitted)| !admitted).map(|(stored, _)| *stored).collect();
    judged
        .iter()
        .filter(|(stored, admitted)| {
            *admitted
                && !refused
                    .iter()
                    .any(|later| competes(later, stored) && started_order(later, stored) == Ordering::Greater)
        })
        .map(|(stored, _)| (*stored).clone())
        .collect()
}

/// The kind of attempt a receipt is, for which receipts shadow which.
#[derive(PartialEq)]
enum Class<'a> {
    Whole,
    Reach(&'a str),
}

/// A receipt's class; `None` for one no lookup counts: `not available`, a `--failed`, `--only` or `reproduce` run, a
/// receipt with `only` names under any scope, a reach member stored under another scope, or a `Reach` scope without a
/// reach member.
fn class(stored: &StoredReceipt) -> Option<Class<'_>> {
    if stored.receipt.outcome.verdict == Verdict::NotAvailable || stored.receipt.only.is_some() {
        return None;
    }
    match (&stored.scope, &stored.receipt.reach) {
        (RunScope::Whole | RunScope::NoCheckFile, None) => Some(Class::Whole),
        (RunScope::Reach, Some(reach)) => Some(Class::Reach(&reach.base)),
        _ => None,
    }
}

/// Whether two receipts are attempts at the same thing: one key, one platform, one class.
fn competes(a: &StoredReceipt, b: &StoredReceipt) -> bool {
    class(a).is_some_and(|kind| class(b) == Some(kind))
        && a.receipt.platform == b.receipt.platform
        && key_of(&a.receipt) == key_of(&b.receipt)
}
