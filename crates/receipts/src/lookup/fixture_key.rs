use crate::key::ReceiptKey;

/// The key every fixture receipt carries: its `code.before` and `check.definition_hash`.
pub(in crate::lookup) fn fixture_key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}
