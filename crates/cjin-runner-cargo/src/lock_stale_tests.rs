use super::lock_stale;

#[test]
fn classifies_only_tracked_lock_refusals_once() {
    let last = "tool fault: lock-stale; slower path: cargo update --workspace --manifest-path /my repo/Cargo.toml, then commit /my repo/Cargo.lock, then the same command";
    for refusal in [
        "error: cannot update the lock file /my repo/Cargo.lock because --locked was passed to prevent this",
        "error: cannot create the lock file /my repo/Cargo.lock because --locked was passed to prevent this",
        "error: the lock file /my repo/Cargo.lock needs to be updated but --locked was passed to prevent this",
    ] {
        let error = format!("4:Cargo build failed: {refusal}\nmore output");
        assert_eq!(lock_stale(false, &error), None, "{refusal}");
        let fault = lock_stale(true, &error).unwrap();
        assert_eq!(fault.lines().next_back(), Some(last), "{refusal}");
        assert!(fault.lines().next().unwrap().contains("/my repo/Cargo.lock"), "{refusal}");
        assert_eq!(lock_stale(true, &fault), None, "{refusal}");
    }
    assert_eq!(lock_stale(true, "4:error: failed to parse the lock file /my repo/Cargo.lock"), None);
}
