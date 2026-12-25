use crate::{unknown_level::unknown_level, Declared};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn note_without_level(
    listed: &BTreeMap<String, BTreeSet<String>>, unplaced: &BTreeSet<String>, candidates: &BTreeMap<String, Declared>,
    levels: &[String], named: &mut BTreeSet<String>, findings: &mut Vec<String>,
) {
    let mut count = 0;
    for (file, tests) in listed {
        let Some(level @ (Declared::Undeclared | Declared::Unlisted(_))) = candidates.get(file) else { continue };
        if !named.insert(file.clone()) {
            continue;
        }
        let prefix = if let Declared::Unlisted(word) = level {
            format!("{} It", unknown_level(file, word, levels))
        } else {
            format!("{file} declares no level and")
        };
        count += tests.len();
        findings.push(format!("{prefix} lies in no zone, and jin.toml's levels have no level above the zones, so it has no \
            level to run at and is left out. Fix one of two ways: add its path to the zone whose code it tests (paths = \
            [..., {file:?}] in that [[zone]] of jin.toml), or add a level above the zones to jin.toml's levels."));
    }
    count += unplaced.iter().filter(|test| named.insert((*test).clone())).count();
    match count {
        0 => {}
        1 => findings.push("1 test was left out: it declares no listed level and has no level to run at.".into()),
        n => findings.push(format!("{n} tests were left out: they declare no listed level and have no level to run at.")),
    }
}
