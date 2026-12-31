#[test]
fn merged_pipes_drain_to_stdout() {
    let drained = crate::Pipes::merged(std::io::Cursor::new(b"out"), None).drain();
    assert_eq!(drained.stdout, b"out");
    assert!(drained.stderr.is_empty());
    assert!(!drained.held);
    assert!(drained.holders.is_empty());
}
