use super::Ticket;

#[test]
fn dropping_a_ticket_removes_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ticket");
    std::fs::write(&path, b"ticket").unwrap();
    drop(Ticket(path.clone()));
    assert!(!path.try_exists().unwrap());
}
