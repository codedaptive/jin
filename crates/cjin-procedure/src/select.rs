//! Which tests of a node at a level the change needs (rulings 8, 20, 21, 33).
use crate::scope::{Changed, Scope};
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::{LIST, OUT, STAT, WT};
use cjin_ting::Passage;
use std::collections::{BTreeMap, BTreeSet};

/// The tests picked for one node at one level: with `all` (a full run) every test of the node there; the test files
/// whose every test runs (Ting reaches them, they are new or changed, or, above the zones, they reach a zone that
/// changed), each with why; the test files Ting reaches only through uncertain edges, whose tests run only when no
/// earlier run recorded their reads (ruling 39); and the test ids an earlier run saw read a changed file, each run by
/// its own id.
#[derive(Debug, Default, Clone)]
pub(crate) struct Selection {
    pub all: Option<String>,
    pub files: BTreeMap<String, Vec<String>>,
    pub uncertain: BTreeMap<String, Vec<String>>,
    pub ids: BTreeMap<String, Vec<String>>,
}

impl Selection {
    pub(crate) fn add(map: &mut BTreeMap<String, Vec<String>>, key: &str, why: String) {
        let reasons = map.entry(key.to_string()).or_default();
        if !reasons.contains(&why) {
            reasons.push(why);
        }
    }
}

/// The tests of node `id` at `level` the change needs: the test files Ting reaches from the changed files, the test
/// files that are themselves new or changed, the product files changed (their tests run, ruling 19), and the ids whose
/// earlier recorded reads include a changed file or a changed declared outside file, or whose stored result was built
/// from a changed file (ruling 69: what a test is built from decides what its result covers; never a read), or from
/// the list of names of a folder holding a changed file, at any depth, that differs now (a source added in a new
/// subfolder of a Swift target changes the list of its target's folder), when the file each id is written
/// in belongs to this node at this level (an id whose path lies outside the node is passed over from the id alone;
/// nothing is listed or built). A test file Ting
/// reaches only through uncertain edges is kept apart (ruling 39). Above the zones, a test file that reaches a zone
/// whose files differ from the repository's receipt (or, with none, the base) is picked unless Ting says the reach
/// goes through the zone's interface (ruling 8), and `findings` says so each time; one that reaches the zone only
/// through uncertain edges stays apart as uncertain; in a full run, every zone in scope counts.
/// With `full`, every test of the node at that level. Nothing else.
pub(crate) fn select(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, full: Option<&str>,
    findings: &mut Vec<String>) -> Result<Selection, String> {
    let mut picked = Selection { all: full.map(|because| format!("full run: {because}")), ..Selection::default() };
    if let Some(reach) = scope.reach.get(&changed.files) {
        for test in reach.tests.keys().filter(|f| scope.owns(id, level, f) || scope.owns_product(id, level, f)
            || scope.runs_undeclared(id, level, f)) {
            if reach.uncertain.contains(test) {
                Selection::add(&mut picked.uncertain, test, "reached through uncertain edges".to_string());
            } else {
                Selection::add(&mut picked.files, test, "reached from the change".to_string());
            }
        }
    }
    for file in changed.files.iter().filter(|f| scope.owns(id, level, f) || scope.runs_undeclared(id, level, f)
        && (scope.guessed.contains(*f) || scope.unread.contains_key(*f) || cjin_cases::is_test_module_file(f))) {
        Selection::add(&mut picked.files, file, "new or changed test file".to_string());
    }
    for file in changed.files.iter().filter(|f| !scope.declared.contains_key(*f) && scope.owns_product(id, level, f)) {
        Selection::add(&mut picked.files, file, "changed".to_string());
    }
    if id == ROOT {
        let mut zones = scope.zones_of(&changed.files);
        if full.is_some() {
            zones.extend(scope.zones.iter().filter(|z| !zones.contains(z)).cloned().collect::<Vec<_>>());
        }
        for zone in &zones {
            for (test, sure) in scope.zone_reach(world, zone)?.iter()
                .filter(|(f, _)| scope.owns(id, level, f) || scope.runs_undeclared(id, level, f)) {
                let why = match world.ting.passage(test, &scope.node(zone).paths).map_err(|e| format!("3:{e}"))? {
                    Passage::Through => continue,
                    Passage::Around => format!("{test} reaches {zone} around its interface; the zone's receipt is not trusted for it."),
                    Passage::CannotSay => format!("Ting cannot yet say whether {test} reaches {zone} through its interface."),
                };
                if !findings.contains(&why) {
                    findings.push(why);
                }
                if *sure {
                    Selection::add(&mut picked.files, test, format!("reaches {zone}, which changed"));
                } else {
                    Selection::add(&mut picked.uncertain, test, format!("reaches {zone}, which changed, only through uncertain edges"));
                }
            }
        }
    }
    picked.uncertain.retain(|file, _| !picked.files.contains_key(file));
    let mut reads = Vec::new();
    let mut above: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    let mut own: BTreeSet<&str> = BTreeSet::new();
    for file in &changed.files {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        own.insert(folder);
        reads.extend([(WT, file.as_str(), file), (STAT, file.as_str(), file), (LIST, folder, file)]);
        let mut ancestor = folder;
        while let Some((parent, _)) = ancestor.rsplit_once('/') {
            above.entry(parent).or_default().push(file);
            ancestor = parent;
        }
    }
    reads.extend(changed.outside.iter().map(|file| (OUT, file.as_str(), file)));
    let mut belongs: BTreeMap<String, bool> = BTreeMap::new();
    let mut found: Vec<(String, String)> = Vec::new();
    let mut built: Vec<(String, String, String)> = Vec::new();
    let mut asked: BTreeMap<(String, String), bool> = BTreeMap::new();
    for (kind, name, file) in reads {
        let read = world.store.readers(kind, name).map_err(|e| format!("4:{e}"))?;
        for (test, _) in &read {
            let how = if kind == OUT { "was built from or read" } else { "read" };
            found.push((test.clone(), format!("an earlier run {how} {file}")));
        }
        if kind == WT {
            for (test, key) in world.store.tests_for_paths(name, None).map_err(|e| format!("4:{e}"))? {
                if !read.iter().any(|(t, _)| *t == test) {
                    built.push((test, key, format!("its stored result was built from {file}, which changed")));
                }
            }
        }
        if kind == LIST {
            let why = format!("it is built from the files of {name}, and {file} was added there or removed");
            built.extend(members(world, changed_listing(world, name, &read, &why)?, &[file], &mut asked));
        }
    }
    for (folder, files) in above.into_iter().filter(|(folder, _)| !own.contains(folder)) {
        let named: Vec<&str> = files.iter().map(|f| f.as_str()).collect();
        let why = format!("it is built from the files of {folder}, and {} was added below it or removed", named.join(", "));
        built.extend(members(world, changed_listing(world, folder, &BTreeSet::new(), &why)?, &files, &mut asked));
    }
    if !built.is_empty() {
        let tests: Vec<String> = built.iter().map(|(t, _, _)| t.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        let latest = world.store.registrations_of(&tests).map_err(|e| format!("4:{e}"))?.latest_key;
        found.extend(built.into_iter().filter(|(test, key, _)| latest.get(test).is_none_or(|k| k == key)).map(|(t, _, why)| (t, why)));
    }
    for (test, why) in found {
        if !belongs.contains_key(&test) {
            let near = world.config.runners.iter().find_map(|runner| TestCase::parse(&test, runner)).is_some_and(|case| scope.near(id, &case));
            let ours = near && owner_file(world, scope, &test)?.is_some_and(|f| scope.owns(id, level, &f)
                || scope.owns_product(id, level, &f) || scope.runs_undeclared(id, level, &f));
            belongs.insert(test.clone(), ours);
        }
        if belongs[&test] {
            Selection::add(&mut picked.ids, &test, why);
        }
    }
    Ok(picked)
}

/// The registrations of `built`, picked because a folder's list of names changed when `files` were added or removed,
/// whose test is built from one of `files` (each looked at, k14 review) as its runner resolves it now, or whose runner cannot tell (k13 review): a file the
/// build tool does not take (a note beside a Swift target's sources, a file its manifest excludes) picks no test. A
/// member removed is picked by its own row. Each runner is asked once per test file and changed file (`asked`).
fn members(world: &World, built: Vec<(String, String, String)>, files: &[&String], asked: &mut BTreeMap<(String, String), bool>)
    -> Vec<(String, String, String)> {
    built.into_iter().filter(|(test, _, _)| {
        let Some((runner, case)) = world.config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else { return true };
        files.iter().any(|file| *asked.entry((format!("{}:{}", runner.name, case.file()), file.to_string()))
            .or_insert_with(|| world.runners.runner(&runner.kind).builds_from(&case, file) != Some(false)))
    }).collect()
}

/// The (test, key) of each registration built from, or reading, the list of names in `folder` as it was before, now
/// that it differs, with `why`; none of `read` (already picked as its readers).
fn changed_listing(world: &World, folder: &str, read: &BTreeSet<(String, String)>, why: &str) -> Result<Vec<(String, String, String)>, String> {
    let now = world.rows.now(LIST, folder).hash;
    let current = world.store.built_from(LIST, folder, Some(&now)).map_err(|e| format!("4:{e}"))?;
    Ok(world.store.built_from(LIST, folder, None).map_err(|e| format!("4:{e}"))?.into_iter()
        .filter(|(test, key)| !current.contains(&(test.clone(), key.clone())) && !read.iter().any(|(t, _)| t == test))
        .map(|(test, key)| (test, key, why.to_string())).collect())
}
