pub(crate) fn same_manifest(kept: &str, now: &str) -> bool {
    !cjin_rows::never_equal(now) && !cjin_rows::never_equal(kept) && kept == now
}

#[cfg(test)]
#[path = "same_manifest_tests.rs"]
mod tests;
