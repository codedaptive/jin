// codechi:test zit
mod stand_ins;
use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use cjin_store::{History, Inventories};
use stand_ins::Repo;
use std::collections::BTreeMap;

const HOLDER: &str = "a/test_gone.py";

fn repo_with_kept_roles() -> Repo {
    let mut repo = Repo::new();
    let text = "# codechi:test zut\npass\n";
    repo.declared.push((HOLDER.into(), "zut".into()));
    repo.outcomes.insert("py:a/test_gone.py::test_gone".into(), "pass".into());
    repo.blobs.insert("c0de01".into(), text.into());
    repo.states.insert(HOLDER.into(), "c0de01".into());
    repo.base = repo.states.clone();
    repo.listing_rows = true;
    repo.materialise();
    repo
}

fn save_roles(repo: &Repo) {
    let states = FileStates(repo.states.clone());
    let roles = FileRoles(BTreeMap::from([(HOLDER.into(), FileRole::TestFile)]));
    let code = states.code_hash(&["a".into()]);
    let mut declaration_free = states;
    declaration_free.0.insert(HOLDER.into(), cjin_rows::declaration_free_hash(b"# codechi:test zut\npass\n"));
    let free_code = declaration_free.code_hash(&["a".into()]);
    let key = repo.store.inventories_of("py:a").unwrap().last().unwrap().key.clone();
    let note = format!("py:a\t{code}\t\t{}\t{free_code}\t{key}", roles.note_field());
    repo.store.save_feedback(cjin_store::LISTING_NOTE_KIND, &["py:a".into()], &note).unwrap();
}

#[test]
fn a_later_prove_keeps_listing_roles() {
    let mut repo = repo_with_kept_roles();
    let (first, result) = repo.prove("rit", None, false, true);
    result.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    save_roles(&repo);
    let before = repo.store.findings().unwrap().into_iter().rev().find(|(kind, message)|
        kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).unwrap().1;
    let before_fields: Vec<_> = before.split('\t').collect();
    assert_eq!(before_fields.len(), 6);
    assert_eq!(before_fields[5], repo.store.inventories_of("py:a").unwrap().last().unwrap().key);
    repo.store.save_feedback(cjin_store::LISTING_NOTE_KIND, &["py:other".into()], "py:other\tmarker\t").unwrap();
    repo.edit("a/src.py", "body02");
    std::fs::write(repo.top().join("a/src.py"), "changed body\n").unwrap();
    let listed_before = repo.listed.lock().unwrap().iter().filter(|source| *source == "py:a").count();
    let (second, result) = repo.prove("rit", None, false, true);
    result.unwrap_or_else(|e| panic!("{e:?} {}", second.text()));
    assert_eq!(repo.listed.lock().unwrap().iter().filter(|source| *source == "py:a").count(), listed_before);
    let notes = repo.store.findings().unwrap();
    let marker = notes.iter().position(|(kind, message)|
        kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:other\t")).unwrap();
    let newest = notes.iter().rposition(|(kind, message)|
        kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).unwrap();
    assert!(newest > marker);
    let after_fields: Vec<_> = notes[newest].1.split('\t').collect();
    assert_eq!(after_fields.get(1).copied(), Some(FileStates(repo.states.clone()).code_hash(&["a".into()]).as_str()));
    assert_eq!(after_fields.get(3..6), Some(&before_fields[3..6]));
}

#[test]
fn a_later_prove_does_not_carry_roles_past_an_unreadable_free_hash() {
    let mut repo = repo_with_kept_roles();
    let (first, result) = repo.prove("rit", None, false, true);
    result.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    save_roles(&repo);
    let newer = "py:a\tcode\t\t{\"a/test_gone.py\":\"TestFile\"}\tunreadable:1";
    repo.store.save_feedback(cjin_store::LISTING_NOTE_KIND, &["newer-key".into()], newer).unwrap();
    let notes = repo.store.findings().unwrap();
    let before: Vec<_> = notes.iter().filter(|(kind, message)|
        kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).collect();
    assert_eq!(before.len(), 2);
    assert_eq!(before[0].1.split('\t').count(), 6);
    assert_eq!(before[1].1, newer);
    repo.edit("a/src.py", "body02");
    std::fs::write(repo.top().join("a/src.py"), "changed body\n").unwrap();
    let listed_before = repo.listed.lock().unwrap().iter().filter(|source| *source == "py:a").count();
    let (second, result) = repo.prove("rit", None, false, true);
    result.unwrap_or_else(|e| panic!("{e:?} {}", second.text()));
    assert_eq!(repo.listed.lock().unwrap().iter().filter(|source| *source == "py:a").count(), listed_before);
    let notes = repo.store.findings().unwrap();
    let newest = notes.iter().rev().find(|(kind, message)|
        kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).unwrap();
    let fields: Vec<_> = newest.1.split('\t').collect();
    assert_eq!(fields.len(), 6, "{}", newest.1);
    assert_eq!(fields[3], "", "{}", newest.1);
    assert_eq!(fields[4], "", "{}", newest.1);
    assert_eq!(fields[5], repo.store.inventories_of("py:a").unwrap().last().unwrap().key);
}

macro_rules! non_answering_prove_rows {
    ($( $name:ident: $label:literal ),+ $(,)?) => {
        $(#[test]
        fn $name() {
        let label = $label;
        let mut repo = repo_with_kept_roles();
        let (first, result) = repo.prove("rit", None, false, true);
        result.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
        save_roles(&repo);
        let notes = repo.store.findings().unwrap();
        let older = &notes.iter().rev().find(|(kind, message)|
            kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).unwrap().1;
        let fields: Vec<_> = older.split('\t').collect();
        let newer = match label {
            "unmatched key" => format!("py:a\t{}\t\t{}\t{}\tmissing-inventory", fields[1], fields[3], fields[4]),
            "partial note" => format!("py:a\t{}", fields[1]),
            _ => unreachable!(),
        };
        repo.store.save_feedback(cjin_store::LISTING_NOTE_KIND, &["newer-key".into()], &newer).unwrap();
        repo.edit("a/src.py", "body02");
        std::fs::write(repo.top().join("a/src.py"), "changed body\n").unwrap();
        let (second, result) = repo.prove("rit", None, false, true);
        result.unwrap_or_else(|e| panic!("{label}: {e:?} {}", second.text()));
        let notes = repo.store.findings().unwrap();
        let newest = notes.iter().rev().find(|(kind, message)|
            kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).unwrap();
        assert_ne!(newest.1, newer, "{label}");
        let fields: Vec<_> = newest.1.split('\t').collect();
        assert_eq!(fields.get(3).copied().unwrap_or(""), "", "{label}: {}", newest.1);
        assert_eq!(fields.get(4).copied().unwrap_or(""), "", "{label}: {}", newest.1);
        })+
    };
}

non_answering_prove_rows! {
    a_later_prove_does_not_carry_roles_past_an_unmatched_key: "unmatched key",
    a_later_prove_does_not_carry_roles_past_a_partial_note: "partial note",
}

macro_rules! dropped_listing_rows {
    ($( $name:ident: ($kind:literal, $why:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if !stand_ins::told_row_in_child(stringify!($name), stringify!($name)) { return; }
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            match $kind {
                "fatal" => repo.broken.push("py:a".into()),
                "timeout" => repo.faulting.push("py:a".into()),
                "pending" => repo.failing.push("py:a".into()),
                "untraced" => repo.untraced_once.push("py:a".into()),
                "bound" => repo.bounded_listings.push("py:a".into()),
                "stop" => repo.stopping.push("py:a".into()),
                _ => unreachable!(),
            }
            let older = if $why.is_none() {
                "py:a\tolder\t\t{\"a/test_gone.py\":\"TestFile\"}\tfree"
            } else {
                "py:a\tolder\told reason"
            };
            repo.store.save_feedback(cjin_store::LISTING_NOTE_KIND, &["py:a".into()], older).unwrap();
            let (report, _) = repo.prove("zut", Some("a"), false, true);
            assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:a"), "{}", report.text());
            let notes = repo.store.findings().unwrap();
            let newest = &notes.iter().rev().find(|(kind, note)|
                kind == cjin_store::LISTING_NOTE_KIND && note.starts_with("py:a\t")).unwrap().1;
            if let Some(why) = $why {
                let fields: Vec<_> = newest.split('\t').collect();
                assert_eq!(fields.len(), 3, "{newest:?}");
                assert_eq!(fields[1], cjin_rows::NO_READS, "{newest:?}");
                assert!(fields[2].contains(why), "{newest:?}");
            } else {
                assert_eq!(newest, older);
                let roles = FileRoles(BTreeMap::from([(HOLDER.into(), FileRole::TestFile)]));
                assert_eq!(cjin_procedure::newest_kept_roles(&repo.store, "py:a"), Ok(Some(roles)));
            }
        })+
    };
}

dropped_listing_rows! {
    dropped_listing_fatal: ("fatal", Some("a does not compile")),
    dropped_listing_timeout: ("timeout", Some("listing-timeout")),
    dropped_listing_pending: ("pending", Some("a cannot be listed")),
    dropped_listing_untraced: ("untraced", Some("listing pending")),
    dropped_listing_bound_cut: ("bound", None::<&str>),
    dropped_listing_stop_cut: ("stop", None::<&str>),
}
