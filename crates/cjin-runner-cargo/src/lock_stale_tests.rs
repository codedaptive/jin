use super::lock_stale;

#[test]
fn classifies_only_lock_refusals_once() {
    let last = "tool fault: lock-stale; slower path: cargo update --workspace --manifest-path /my repo/Cargo.toml, then commit /my repo/Cargo.lock, then the same command";
    for refusal in [
        "error: cannot update the lock file /my repo/Cargo.lock because --locked was passed to prevent this",
        "error: cannot create the lock file /my repo/Cargo.lock because --locked was passed to prevent this",
        "error: the lock file /my repo/Cargo.lock needs to be updated but --locked was passed to prevent this",
    ] {
        let fault = lock_stale(format!("4:Cargo build failed: {refusal}\nmore output"));
        assert_eq!(fault.lines().last(), Some(last), "{refusal}");
        assert!(fault.lines().next().unwrap().contains("/my repo/Cargo.lock"), "{refusal}");
        assert_eq!(lock_stale(fault.clone()), fault, "{refusal}");
    }
    let other = "4:error: failed to parse the lock file /my repo/Cargo.lock";
    assert_eq!(lock_stale(other.into()), other);
}
