pub(crate) fn has_stored_result(regs: &cjin_store::Registrations, id: &str) -> bool {
    matches!(regs.latest_key.get(id), Some(cjin_store::Newest::Unusable(_)))
        || regs.by_test.get(id).is_some_and(|keys| keys.keys().any(|key| key.starts_with(cjin_store::CARGO_EVIDENCE)))
}
