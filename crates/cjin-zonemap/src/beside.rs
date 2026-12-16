//! Test files that sit beside the code (ruling 56) and test files that declare no level (ruling 55): what each was
//! measured to use, where it belongs, and the line it needs.
use crate::reach::{possible, zone_of};
use crate::Survey;
use std::collections::{BTreeMap, BTreeSet};

/// The zones other than its own whose code `file` was measured to use: Ting's direct uses of that file alone
/// (`survey.used`), less those its build unit rules out (it depends on no unit of the zone, `reach::possible`). What
/// the unit holding the file depends on adds no use: one file of a test target that depends on two units may use one.
pub fn zones_used(survey: &Survey, file: &str) -> BTreeSet<String> {
    let own = zone_of(survey, file);
    survey.used.iter().filter(|(zone, users)| users.contains(file) && possible(survey, file, zone) && Some(*zone) != own.as_ref())
        .map(|(zone, _)| zone.clone()).collect()
}

/// Where each test file of `tests` that lies in no zone goes: into the one zone it was measured to use, or, when it
/// uses several zones or none, left outside the zones, with those zones. A test unit's folder (one of `units`, a Swift
/// test target) is placed whole when every test file of it in no zone goes to the same zone; otherwise its files are
/// placed one by one.
pub fn placements(survey: &Survey, tests: &BTreeSet<String>, units: &[String]) -> (Vec<(String, String)>, Vec<(String, Vec<String>)>) {
    let mut each: BTreeMap<String, String> = BTreeMap::new();
    let mut outside = Vec::new();
    for file in tests.iter().filter(|f| zone_of(survey, f).is_none()) {
        let used = zones_used(survey, file);
        if used.len() == 1 {
            each.insert(file.clone(), used.into_iter().next().unwrap_or_default());
        } else {
            outside.push((file.clone(), used.into_iter().collect()));
        }
    }
    let mut placed: BTreeSet<(String, String)> = BTreeSet::new();
    for folder in units {
        let files: Vec<&String> = tests.iter().filter(|f| zone_of(survey, f).is_none() && cjin_cases::path_within(folder, f)).collect();
        let zones: BTreeSet<Option<&String>> = files.iter().map(|f| each.get(*f)).collect();
        if let (false, [Some(zone)]) = (files.is_empty(), zones.into_iter().collect::<Vec<_>>().as_slice()) {
            placed.insert(((*zone).clone(), folder.clone()));
            for file in files {
                each.remove(file);
            }
        }
    }
    placed.extend(each.into_iter().map(|(file, zone)| (zone, file)));
    let mut placed: Vec<(String, String)> = placed.into_iter().collect();
    placed.sort_by(|a, b| a.1.cmp(&b.1));
    (placed, outside)
}

/// `text` (a `jin.toml`) with each of `adds` (zone, path) added to that zone's one-line `paths = [...]`; None when a
/// zone's table or such a line in it cannot be found, so the file is left as it is.
pub fn add_paths(text: &str, adds: &[(String, String)]) -> Option<String> {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    for (zone, path) in adds {
        let mut table = None;
        let mut found = None;
        for (n, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                table = (trimmed == "[[zone]]").then_some(n);
            } else if table.is_some() && name_of(trimmed) == Some(zone.as_str()) {
                found = table;
            }
        }
        let start = found?;
        let at = lines.iter().enumerate().skip(start + 1).take_while(|(_, l)| !l.trim().starts_with('['))
            .find(|(_, l)| l.trim().starts_with("paths") && l.trim().ends_with(']')).map(|(n, _)| n)?;
        let line = &lines[at];
        let end = line.rfind(']')?;
        let inner = line[..end].rsplit_once('[').map_or("", |(_, inner)| inner.trim());
        let sep = if inner.is_empty() { "" } else { ", " };
        lines[at] = format!("{}{sep}{path:?}{}", &line[..end], &line[end..]);
    }
    Some(lines.join("\n") + "\n")
}

/// The value of a `name = "..."` line.
fn name_of(line: &str) -> Option<&str> {
    let value = line.strip_prefix("name")?.trim_start().strip_prefix('=')?.trim();
    Some(value.trim_matches(|c| c == '"' || c == '\''))
}

/// The level `file` is proposed at, from what it was measured to use (ruling 63): `above`, the first level above the
/// zones, when it lies in no zone (and is not `placed` in one) or uses another zone's code; else `zone`, the zone level,
/// when it uses two or more source files of its own zone (`survey.own`); else `lowest`.
pub fn proposed_level<'a>(survey: &Survey, file: &str, placed: bool, lowest: &'a str, zone: &'a str, above: &'a str) -> &'a str {
    let zoned = placed || zone_of(survey, file).is_some();
    if !zoned || zones_used(survey, file).len() > usize::from(placed) {
        above
    } else if survey.own.get(file).copied().unwrap_or(0) >= 2 {
        zone
    } else {
        lowest
    }
}
