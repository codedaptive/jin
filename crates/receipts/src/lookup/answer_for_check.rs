use crate::key::ReceiptKey;
use crate::platform::current_platform;
use crate::receipt::StoredReceipt;

use super::{answer_on_platform, Answer, CheckRules};

/// What answers the check on `key` under `rules`, asked on this machine's platform (`current_platform`): the answer
/// of `answer_on_platform`, which also lists the named platforms still owed a proof.
///
/// `fresh` is not applied here: the cli drops the answer of a `fresh` check and runs it instead.
pub fn answer_for_check(candidates: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules) -> Option<Answer> {
    answer_on_platform(candidates, key, rules, &current_platform()).answer
}
