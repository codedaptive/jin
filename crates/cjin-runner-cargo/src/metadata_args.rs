pub(super) fn metadata_args(manifest: &str, host: &str, locked: bool) -> Vec<String> {
    let mut args = ["metadata", "--format-version", "1", "--filter-platform", host, "--manifest-path", manifest].map(String::from).to_vec();
    if locked {
        args.push("--locked".into());
    }
    args
}

#[cfg(test)]
#[path = "metadata_args_tests.rs"]
mod tests;
