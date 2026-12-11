use std::collections::BTreeMap;

use crate::receipt::Receipt;

/// The name of each variable whose entry differs between `receipt`'s `code.caller_env` and `asked`, the caller's
/// values now (spec s8: "The reply names each variable that differs, never its value."): a value changed, unset on one
/// side and set on the other, a name the receipt does not record, or one it records that `asked` does not give. Each
/// name once, sorted; never a value or its hash.
pub fn differing_caller_env(receipt: &Receipt, asked: &BTreeMap<String, Option<String>>) -> Vec<String> {
    let recorded = &receipt.code.caller_env;
    let mut names: Vec<String> = recorded
        .keys()
        .chain(asked.keys())
        .filter(|name| recorded.get(*name) != asked.get(*name))
        .cloned()
        .collect();
    names.sort();
    names.dedup();
    names
}
