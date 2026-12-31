// codechi:test zut
use super::git_fault;

#[test]
fn git_fault_hides_credentials_in_arguments() {
    let fault = git_fault(&["fetch", "https://user:secret@host/r"], std::time::Instant::now(), "failed");
    assert!(!fault.cause.contains("secret"));
    assert!(fault.cause.starts_with("git fetch https://***@host/r:"));
}
