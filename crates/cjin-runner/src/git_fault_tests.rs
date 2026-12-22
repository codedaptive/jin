// codechi:test zut
use super::git_fault;

#[test]
fn git_fault_hides_credentials_in_arguments() {
    let fault = git_fault(&["fetch", "https://user:secret@host/r"], "failed");
    assert!(!fault.contains("secret"));
    assert!(fault.starts_with("4:git fetch https://***@host/r:"));
}
