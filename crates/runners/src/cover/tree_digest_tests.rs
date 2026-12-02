use super::tree_digest::tree_digest;
use receipts::{CoverEntry, EntryContent};

fn file(path: &str, bytes: &[u8], executable: bool) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable, bytes: bytes.into() } }
}

#[test]
fn tree_digest_cases() {
    let a = file("a", b"hello", false);
    let b = file("b", b"world", false);
    for (name, entries, expected) in [
        ("empty", vec![], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("one framed entry", vec![a.clone()], "1bcc1406e818b917be13248a8d738907766601f983dbb11df622d90e0099b5df"),
    ] {
        assert_eq!(tree_digest(&entries), expected, "{name}");
    }
    assert_eq!(tree_digest(&[a.clone(), b.clone()]), tree_digest(&[b, a.clone()]), "path order");
    let original = tree_digest(&[a]);
    for (name, changed) in [
        ("content", file("a", b"goodbye", false)),
        ("exec", file("a", b"hello", true)),
        ("path", file("renamed", b"hello", false)),
        ("kind", CoverEntry { path: "a".into(), content: EntryContent::Link { target: "hello".into() } }),
    ] {
        assert_ne!(tree_digest(&[changed]), original, "{name}");
    }
}
