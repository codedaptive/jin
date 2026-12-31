// codechi:test zut
use super::file_reads::FileReads;
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use super::read_files::read_files as subject;
use crate::store_call::StoreCall;
use cjin_rows::Row;
use cjin_store::{Paths, Unusable};
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

type Key = (String, String);

struct StandIn {
    answers: HashMap<(String, Option<String>), BTreeSet<Key>>,
    reads: Cell<usize>,
    fail: Option<(usize, String)>,
}

impl Paths for StandIn {
    fn groups_of(&self, _: &[Key]) -> Result<HashMap<Key, Vec<Row>>, String> {
        unreachable!()
    }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        let read = self.reads.get() + 1;
        self.reads.set(read);
        if let Some((at, error)) = &self.fail {
            if read == *at { return Err(error.clone()); }
        }
        Ok(self.answers.get(&(name.into(), hash.map(str::to_owned))).cloned().unwrap_or_default())
    }
    fn readers(&self, _: &str, _: &str) -> Result<BTreeSet<Key>, String> {
        unreachable!()
    }
}

fn read_files(case: &str, budget_passed: bool) {
    let mut store = StandIn { answers: HashMap::new(), reads: Cell::new(0), fail: None };
    store.answers.insert(("a".into(), Some("ha".into())), [("test-a".into(), "key-a".into())].into());
    store.answers.insert(("b".into(), None), [("test-b".into(), "old-key".into())].into());
    let mut files = vec![("a".into(), "ha".into()), ("b".into(), "hb".into()), ("c".into(), "hc".into())];
    let mut call = StoreCall::saying(crate::store_call::CallKind::TestsFor, |_| {});
    let deadline = cjin_store::Deadline::new(Duration::ZERO).check("tests_for_paths", Instant::now()).unwrap_err().to_string();
    match case {
        "current" => files.truncate(1),
        "deadline" | "window" | "unlatched" => {
            call = call.with_deadline(Duration::ZERO);
            store.fail = Some((2, call.deadline().check("tests_for_paths", Instant::now()).unwrap_err().to_string()));
            if case == "window" { call.deadline().window(Duration::from_secs(300)); }
        }
        "locked_at_deadline" => { call = call.with_deadline(Duration::ZERO); store.fail = Some((2, Unusable::new("locked").to_string())); }
        "unusable" => store.fail = Some((2, Unusable::new("locked").to_string())),
        "open" => call.missing("4:locked"),
        "error" => store.fail = Some((2, "plain error".into())),
        "duplicate" => files.push(("a".into(), "ha".into())),
        "then_deadline" | "then_swallowed" | "then_unusable" | "locked_first" | "deadline_first" => {
            store.answers.insert(("b".into(), Some("hb".into())), [("test-b".into(), "key-b".into())].into());
            if case != "then_unusable" { call = call.with_deadline(Duration::ZERO); }
        }
        _ => {}
    }
    let mut seen = Vec::new();
    let result = subject(&store, &files, &call, &|| budget_passed, &mut |entries| {
        seen.push(entries.to_vec());
        if seen.len() == 2 {
            match case {
                "then_deadline" => return Err(deadline.clone()),
                "then_unusable" => return Err(Unusable::new("failed").to_string()),
                "then_swallowed" => call.missing(&deadline),
                "locked_first" => { call.missing("4:locked"); call.missing(&deadline); }
                "deadline_first" => { call.missing(&deadline); call.missing("4:locked"); }
                _ => {}
            }
        }
        Ok(())
    });
    if matches!(case, "then_deadline" | "then_swallowed" | "then_unusable" | "locked_first" | "deadline_first") {
        assert_eq!(seen, vec![vec![("test-a".into(), "key-a".into())], vec![("test-b".into(), "key-b".into())]], "{case}");
    } else if matches!(case, "changed_never" | "duplicate") {
        assert_eq!(seen, vec![vec![("test-a".into(), "key-a".into())]], "{case}");
    }
    if case == "error" {
        assert_eq!(result.unwrap_err(), "plain error");
        return;
    }
    let expected = match case {
        "current" => FileReads {
            stored: vec![("a".into(), "test-a".into(), "key-a".into())],
            not_known: vec![],
        },
        "deadline" | "window" | "deadline_first" | "then_deadline" | "then_swallowed" => FileReads {
            stored: vec![("a".into(), "test-a".into(), "key-a".into())],
            not_known: vec![NotKnown { path: "b".into(), reason: Reason::NotChecked }, NotKnown { path: "c".into(), reason: Reason::NotChecked }],
        },
        "unusable" | "locked_at_deadline" | "unlatched" | "locked_first" | "open" | "then_unusable" => FileReads {
            stored: vec![],
            not_known: vec![NotKnown { path: "a".into(), reason: Reason::StoreUnusable }, NotKnown { path: "b".into(), reason: Reason::StoreUnusable }, NotKnown { path: "c".into(), reason: Reason::StoreUnusable }],
        },
        _ => FileReads {
            stored: vec![("a".into(), "test-a".into(), "key-a".into())],
            not_known: vec![NotKnown { path: "b".into(), reason: Reason::Changed }, NotKnown { path: "c".into(), reason: Reason::Never }],
        },
    };
    let actual = result.unwrap();
    assert_eq!(actual, expected, "{case}");
    let named: BTreeSet<_> = files.iter().map(|(name, _)| name.as_str()).collect();
    let stored: BTreeSet<_> = actual.stored.iter().map(|(name, _, _)| name.as_str()).collect();
    let unknown: BTreeSet<_> = actual.not_known.iter().map(|entry| entry.path.as_str()).collect();
    assert_eq!(unknown.len(), actual.not_known.len(), "{case}");
    assert!(stored.is_disjoint(&unknown), "{case}");
    assert_eq!(stored.union(&unknown).copied().collect::<BTreeSet<_>>(), named, "{case}");
    assert_eq!(call.unusable(), !matches!(case, "current" | "changed_never" | "duplicate"), "{case}");
    assert_eq!(store.reads.get(), match case { "open" => 0, "current" => 1, "changed_never" | "duplicate" => 5, _ => 2 }, "{case}");
}

macro_rules! cases {
    ($($name:ident: ($case:literal, $budget_passed:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() { read_files($case, $budget_passed); }
    )+};
}

cases! {
    current_results: ("current", false),
    changed_and_never: ("changed_never", false),
    deadline_on_second_read: ("deadline", true),
    budget_latched_before_window: ("window", true),
    deadline_text_without_budget_latch: ("unlatched", false),
    locked_first: ("locked_first", false),
    deadline_first: ("deadline_first", true),
    unusable_mid_read: ("unusable", false),
    locked_with_expired_budget: ("locked_at_deadline", false),
    unusable_at_open: ("open", false),
    plain_error: ("error", false),
    duplicate_name: ("duplicate", false),
    then_unusable_after_deadline: ("then_deadline", true),
    then_swallowed_after_deadline: ("then_swallowed", true),
    then_unusable_before_deadline: ("then_unusable", false),
}
