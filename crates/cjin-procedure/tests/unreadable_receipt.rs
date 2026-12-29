// codechi:test zit
mod stand_ins;

use cjin_store::History;
use stand_ins::{counting::Counting, Repo};

#[test]
fn proven_names_an_unreadable_receipt_as_missing() {
    let repo = Repo::new();
    let store = Counting::new(&repo.store)
        .with_unread_receipt("zone:a", "zut", "unreadable settings digest");
    let (report, result) = repo.proven_with(&store, "zut", Some("a"));
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 1, "{text}");
    let lines: Vec<_> = text.lines().collect();
    let diagnostics: Vec<_> = lines.iter().copied()
        .filter(|line| line.contains("a stored record cannot be read"))
        .collect();
    assert_eq!(diagnostics, ["finding: zone:a: a stored record cannot be read (unreadable settings digest); it is missing, so zone:a is not proven."], "{text}");
    assert!(lines.last().is_some_and(|line| line.starts_with("not proven: zone:a zut")), "{text}");
    assert!(lines.iter().position(|line| *line == diagnostics[0]).unwrap() < lines.len() - 1, "{text}");
    for unread in store.unread_calls() {
        assert!(!text.contains(&unread.to_string()), "{text}");
        assert!(!repo.said.lock().unwrap().iter().any(|line| line.contains(&unread.to_string())));
    }
    assert!(store.into_writes().is_empty(), "{text}");
}
