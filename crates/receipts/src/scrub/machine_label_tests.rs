use super::machine_label;

#[test]
fn a_configured_name_is_used_trimmed() {
    assert_eq!(machine_label(Some("  ci-runner-3 "), "buildbox-7"), "ci-runner-3");
}

#[test]
fn no_configured_name_gives_a_short_hash_of_the_host_name() {
    // printf '%s' 'buildbox-7' | shasum -a 256
    assert_eq!(machine_label(None, "buildbox-7"), "578793bb4f61");
}

#[test]
fn a_blank_configured_name_counts_as_none() {
    assert_eq!(machine_label(Some("   "), "buildbox-7"), "578793bb4f61");
}

#[test]
fn another_host_gives_another_label() {
    // printf '%s' 'buildbox-8' | shasum -a 256
    assert_eq!(machine_label(None, "buildbox-8"), "876ce84c666d");
}
