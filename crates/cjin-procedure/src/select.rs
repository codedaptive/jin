use crate::changed_listing::changed_listing;
use crate::members::members;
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
    if scope.no_ting && full.is_none() {
        picked.all = Some("full set, Ting not installed".into());
    } else if let Some(reach) = scope.reach.get(&changed.files) {
        for test in reach.tests.keys().filter(|f| scope.owns(id, level, f) || scope.owns_product(id, level, f)
            || scope.runs_undeclared(id, level, f)) {
            if reach.uncertain.contains(test) {
                Selection::add(&mut picked.uncertain, test, "reached through uncertain edges".to_string());
            } else {
                Selection::add(&mut picked.files, test, "reached from the change".to_string());
            }
        }
    }
    for file in changed.files.iter().filter(|f| scope.owns(id, level, f)
        || crate::pick_undeclared::pick_undeclared(scope, id, level, f)) {
        Selection::add(&mut picked.files, file, "new or changed test file".to_string());
    }
    for file in changed.files.iter().filter(|f| !scope.declared.contains_key(*f) && scope.owns_product(id, level, f)) {
        Selection::add(&mut picked.files, file, "changed".to_string());
    }
    if id == ROOT && !scope.no_ting {
        let mut zones = scope.zones_of(&changed.files);
        if full.is_some() {
            zones.extend(scope.zones.iter().filter(|z| !zones.contains(z)).cloned().collect::<Vec<_>>());
        }
        for zone in &zones {
            for (test, sure) in scope.zone_reach(world, zone)?.iter()
                .filter(|(f, _)| scope.owns(id, level, f) || scope.runs_undeclared(id, level, f)) {
                let passage = world.ting.passage(test, &scope.node(zone).paths);
                let why = match passage.map_err(|error| crate::ting_error::ting_error(error, world.top))? {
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
    let mut own: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    let mut listing_readers = BTreeMap::new();
    for file in &changed.files {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        own.entry(folder).or_default().push(file);
        reads.extend([(WT, file.as_str(), file), (STAT, file.as_str(), file), (LIST, folder, file)]);
        let mut ancestor = folder;
        while let Some((parent, _)) = ancestor.rsplit_once('/') {
            above.entry(parent).or_default().push(file);
            ancestor = parent;
        }
        if folder != "." { above.entry(".").or_default().push(file); }
    }
    reads.extend(changed.outside.iter().map(|file| (OUT, file.as_str(), file)));
    let mut belongs: BTreeMap<String, bool> = BTreeMap::new();
    let mut found: Vec<(String, String)> = Vec::new();
    let mut built: Vec<(String, String, String)> = Vec::new();
    let mut asked = BTreeMap::new();
    let mut listing_members = |rows: Vec<(String, String, String)>, files: &[&String]| -> Result<_, String> {
        if rows.is_empty() { return Ok(rows); }
        let ids: Vec<_> = rows.iter().filter_map(|(test, _, _)| world.config.runners.iter()
            .find_map(|r| TestCase::parse(test, r)).map(|case| case.id)).collect();
        let regs = world.store.registrations_of(&ids).map_err(|e| format!("4:{e}"))?;
        Ok(members(&world.config.runners, world.runners, &regs, rows, files, &mut asked))
    };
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
            listing_readers.insert(name, read);
        }
    }
    crate::own_folder_picks::own_folder_picks(world, own, &mut above, listing_readers, &mut listing_members, &mut built)?;
    for (folder, files) in above {
        let why = crate::folder_reason::folder_reason(folder, files.len());
        built.extend(listing_members(changed_listing(world, folder, &BTreeSet::new(), &why)?, &files)?);
    }
    if !built.is_empty() {
        let tests: Vec<String> = built.iter().map(|(t, _, _)| t.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        let latest = world.store.latest_keys(&tests).map_err(|e| format!("4:{e}"))?;
        found.extend(built.into_iter().filter(|(test, key, _)| latest.get(test).and_then(|n| n.usable()).is_none_or(|k| k == key)).map(|(t, _, why)| (t, why)));
    }
    found.extend(crate::env_changed::env_changed(world, changed)?);
    found.extend(crate::manifest_changed::manifest_changed(world, changed, &found)?);
    for (test, why) in found {
        if !belongs.contains_key(&test) {
            let near = world.config.runners.iter().find_map(|runner| TestCase::parse(&test, runner)).is_some_and(|case| scope.near(id, &case));
            let ours = near && owner_file(world, scope, &test)?.is_some_and(|f| scope.owns(id, level, &f)
                || scope.owns_product(id, level, &f) || scope.runs_undeclared(id, level, &f));
            belongs.insert(test.clone(), ours);
        }
        if !belongs[&test] { continue; }
        if !include && ignored.contains(&test) {
            picked.ignored.insert(test);
        } else {
            Selection::add(&mut picked.ids, &test, why);
        }
    }
    Ok(picked)
}
