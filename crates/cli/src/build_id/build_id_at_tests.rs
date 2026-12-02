use super::build_id_at;
use crate::integration::scratch_repo::Scratch;

/// A folder that is no repository, holding `Cargo.lock`, one source file and one file outside `src/`.
fn not_a_repo() -> Scratch {
    let folder = Scratch::new();
    folder.write("Cargo.lock", "lock");
    folder.write("crates/a/src/lib.rs", "one\n");
    folder.write("crates/a/tests/t.rs", "not a source\n");
    folder
}

/// `<head>+` and 12 lowercase hex.
fn dirty_of(id: &str, head: &str) -> bool {
    id.strip_prefix(head).and_then(|rest| rest.strip_prefix('+')).is_some_and(|h12| {
        h12.len() == 12 && h12.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// A case's name, what it does to the committed repository, the packaged value, and whether the id is dirty.
type Row = (&'static str, fn(&Scratch), Option<&'static str>, bool);

#[test]
fn build_id_at_names_the_build_from_the_repository() {
    let rows: [Row; 5] = [
        ("clean", |_| {}, None, false),
        ("clean, packaged ignored", |_| {}, Some("r1"), false),
        ("an edited tracked file", |repo| repo.write("crates/a/src/lib.rs", "two\n"), None, true),
        ("an untracked file under crates/", |repo| repo.write("crates/b/new.rs", "new\n"), None, true),
        ("dirty, packaged ignored", |repo| repo.write("crates/b/new.rs", "new\n"), Some("r1"), true),
    ];
    for (name, change, packaged, dirty) in rows {
        let (repo, head) = Scratch::committed_crate();
        change(&repo);
        let id = build_id_at(&repo.0, packaged);
        match dirty {
            false => assert_eq!(id, head, "{name}"),
            true => assert!(dirty_of(&id, &head), "{name}: {id} is not {head}+<12 hex>"),
        }
    }
    // h12 from `shasum -a 256` over "Cargo.lock\0lock\0crates/a/src/lib.rs\0one\n\0": 055f2238ef17....
    let folder = not_a_repo();
    assert_eq!(build_id_at(&folder.0, None), "src+055f2238ef17", "no repository");
    assert_eq!(build_id_at(&folder.0, Some("")), "src+055f2238ef17", "no repository, packaged empty");
    assert_eq!(build_id_at(&folder.0, Some("r1")), "r1", "no repository, packaged");
}
