use super::MissingStore;
use crate::list_fresh_tests::Folders;
use cjin_rows::{RunEvidence, WatchRoots};
use cjin_runner::BuildRecords;
use cjin_store::{CallKind, CallStart, History};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};
use store_memory::Memory;

struct Links(Mutex<Vec<(PathBuf, PathBuf)>>);

impl WatchRoots for Links {
    fn watch_roots(&self, _: &[String], _: &dyn Fn() -> bool) -> Vec<PathBuf> { unreachable!() }

    fn listing_links(&self, root: &str, keep_going: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> {
        assert_eq!(root, "a");
        assert!(keep_going());
        self.0.lock().unwrap().clone()
    }
}

#[test]
fn each_attempt_keeps_only_the_unwatched_link_it_reached_even_if_its_build_made_it() {
    let memory = Memory::default();
    memory.start_call(&CallStart { pid: 1, started_ms: 1, folder: "/repo".into(), commit: None, kind: CallKind::Prove }).unwrap();
    let links = Links(Mutex::new(vec![
        ("/repo/a/same".into(), "/shared".into()), ("/repo/a/child".into(), "/shared/child".into()),
    ]));
    let started = OnceLock::new();
    let store = MissingStore::new(&memory).with_settlement(&memory).with_listing_rows(&Folders).with_listing_watch(&links, &started);
    started.set(vec!["/repo".into(), "/shared".into()]).unwrap();
    let open = |source: &str, evidence| store.open_listing_draft(
        source, (SystemTime::now(), Instant::now()), (Instant::now(), SystemTime::now()), vec![], (&[], evidence), &|| None, BuildRecords::default,
    ).unwrap();
    open("first:a", RunEvidence::default());
    links.0.lock().unwrap().push(("/repo/a/new".into(), "/shared-other".into()));
    open("second:a", RunEvidence { created: ["/repo/a/new".into()].into(), ..Default::default() });
    links.0.lock().unwrap().clear();
    for source in ["first:a", "second:a"] {
        crate::save_listing_note::<String>(&store, |_| Some("hash".into()), source, None, None, |_| Ok(None)).unwrap();
    }
    let staged = store.take_staged_listings();
    assert_eq!(staged[0].unwatched_link, None);
    assert_eq!(staged[1].unwatched_link.as_deref(), Some("a/new"));
}
