use crate::scope::{Changed, Scope};
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::{LIST, OUT, STAT, WT};
use cjin_ting::Passage;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, Clone)]
pub(crate) struct Selection {
    pub all: Option<String>,
    pub files: BTreeMap<String, Vec<String>>,
    pub uncertain: BTreeMap<String, Vec<String>>,
    pub ignored: BTreeSet<String>,
    pub failure_holds: BTreeMap<String, bool>,
    pub ids: BTreeMap<String, Vec<String>>,
    pub absent: BTreeMap<String, (String, Vec<String>)>,
}

impl Selection {
    pub(crate) fn add(map: &mut BTreeMap<String, Vec<String>>, key: &str, why: String) {
        let reasons = map.entry(key.to_string()).or_default();
        if !reasons.contains(&why) {
            reasons.push(why);
        }
    }
}

pub(crate) fn select(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, full: Option<&str>,
    ignored: &BTreeSet<String>, include: bool, findings: &mut Vec<String>) -> Result<Selection, String> {
    let mut picked = Selection { all: full.map(|because| format!("full run: {because}")), ..Selection::default() };
    let deleted: BTreeSet<&str> = changed.files.iter().map(String::as_str)
        .filter(|file| crate::file_present::file_present(&scope.states, world.rows, file) == Some(false)).collect();
    let current = |file: &str| !deleted.contains(file);
    if let Some(reason) = &scope.wide {
        picked.all = Some(cjin_report::full_set(reason, scope.wide_store, scope.wide_ting.as_deref()));
    } else if let Some(reach) = scope.reach.get(&changed.files) {
        for test in reach.tests.keys().filter(|f| current(f)).filter(|f| scope.owns(id, level, f) || scope.owns_product(id, level, f)
            || scope.runs_undeclared(id, level, f)) {
            if reach.uncertain.contains(test) {
                Selection::add(&mut picked.uncertain, test, "reached through uncertain edges".to_string());
            } else {
                Selection::add(&mut picked.files, test, "reached from the change".to_string());
            }
        }
    }
    for file in changed.files.iter().filter(|f| current(f)).filter(|f| scope.owns(id, level, f) || scope.runs_undeclared(id, level, f)
        && (scope.guessed.contains(*f) || scope.unread.contains_key(*f) || cjin_cases::is_test_module_file(f))) {
        Selection::add(&mut picked.files, file, "new or changed test file".to_string());
    }
    for file in changed.files.iter().filter(|f| !scope.declared.contains_key(*f) && scope.owns_product(id, level, f)) {
        Selection::add(&mut picked.files, file, "changed".to_string());
    }
    if id == ROOT && scope.wide.is_none() {
        let mut zones = scope.zones_of(&changed.files);
        if full.is_some() {
            zones.extend(scope.zones.iter().filter(|z| !zones.contains(z)).cloned().collect::<Vec<_>>());
        }
        for zone in &zones {
            for (test, sure) in scope.zone_reach(world, zone)?.iter().filter(|(f, _)| current(f))
                .filter(|(f, _)| scope.owns(id, level, f) || scope.runs_undeclared(id, level, f)) {
                let why = match world.ting.passage(test, &scope.node(zone).paths).map_err(crate::ting_error::ting_error)? {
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
    let mut found = Vec::new();
    let mut built: Vec<(String, String, String)> = Vec::new();
    let mut asked: BTreeMap<(String, String), bool> = BTreeMap::new();
    for (kind, name, file) in reads {
        let read = world.store.readers(kind, name).map_err(|e| format!("4:{e}"))?;
        for (test, _) in &read {
            let how = if kind == OUT { "was built from or read" } else { "read" };
            found.push((test.clone(), format!("an earlier run {how} {file}"), deleted.get(file.as_str()).copied()));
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
        let latest = world.store.latest_keys(&tests).map_err(|e| format!("4:{e}"))?;
        found.extend(built.into_iter().filter(|(test, key, _)| latest.get(test).and_then(|n| n.usable()).is_none_or(|k| k == key)).map(|(t, _, why)| (t, why, None)));
    }
    found.extend(crate::env_changed::env_changed(world, changed)?.into_iter().map(|(test, why)| (test, why, None)));
    let mut owners = BTreeMap::new();
    for (test, why, deletion) in found {
        if !owners.contains_key(&test) {
            owners.insert(test.clone(), local_owner(world, scope, id, level, &test)?);
        }
        let Some(owner) = owners[&test].as_deref() else { continue };
        if deletion == Some(owner) {
            continue;
        }
        if !include && ignored.contains(&test) {
            picked.ignored.insert(test);
        } else {
            Selection::add(&mut picked.ids, &test, why);
        }
    }
    Ok(picked)
}

fn local_owner(world: &World, scope: &Scope, id: &str, level: &str, test: &str) -> Result<Option<String>, String> {
    let case = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner));
    if !case.is_some_and(|case| scope.near(id, &case)) {
        return Ok(None);
    }
    Ok(owner_file(world, scope, test)?.filter(|f| scope.owns(id, level, f)
        || scope.owns_product(id, level, f) || scope.runs_undeclared(id, level, f)))
}

fn members(world: &World, built: Vec<(String, String, String)>, files: &[&String], asked: &mut BTreeMap<(String, String), bool>)
    -> Vec<(String, String, String)> {
    built.into_iter().filter(|(test, _, _)| {
        let Some((runner, case)) = world.config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else { return true };
        files.iter().any(|file| *asked.entry((format!("{}:{}", runner.name, case.file()), file.to_string()))
            .or_insert_with(|| world.runners.runner(&runner.kind).builds_from(&case, file) != Some(false)))
    }).collect()
}

fn changed_listing(world: &World, folder: &str, read: &BTreeSet<(String, String)>, why: &str) -> Result<Vec<(String, String, String)>, String> {
    let now = world.rows.checked_now(LIST, folder);
    let current = world.store.built_from(LIST, folder, Some(&now)).map_err(|e| format!("4:{e}"))?;
    Ok(world.store.built_from(LIST, folder, None).map_err(|e| format!("4:{e}"))?.into_iter()
        .filter(|(test, key)| !current.contains(&(test.clone(), key.clone())) && !read.iter().any(|(t, _)| t == test))
        .map(|(test, key)| (test, key, why.to_string())).collect())
}
