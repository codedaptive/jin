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
/// uses several zones or none, left outside the zones, with those zones. A folder is placed whole, in place of its
/// files, when every file of it goes to the same zone (ruling 90): each test file of it placed there, every other file
/// of it already in that zone or in none, none left outside; the widest such folder below the top that holds no zone's
/// path is named.
pub fn placements(survey: &Survey, tests: &BTreeSet<String>) -> (Vec<(String, String)>, Vec<(String, Vec<String>)>) {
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
    let goes = folders_going(survey, tests, &each);
    let mut placed: BTreeSet<(String, String)> = BTreeSet::new();
    for (file, zone) in &each {
        let holds_zone = |folder: &str| survey.zones.iter().any(|z| z.paths.iter().any(|p| cjin_cases::path_within(folder, p)));
        let folder = ancestors(file).into_iter()
            .find(|folder| !holds_zone(folder) && goes.get(folder).is_some_and(|to| to.as_deref() == Some(zone.as_str())));
        placed.insert((zone.clone(), folder.unwrap_or_else(|| file.clone())));
    }
    let mut placed: Vec<(String, String)> = placed.into_iter().collect();
    placed.sort_by(|a, b| a.1.cmp(&b.1));
    (placed, outside)
}

/// For each folder holding a file of `each`, the one zone every file of it goes to (None when they go to several, or
/// one is left outside): a file in a zone goes to that zone, a test file to its zone in `each`, any other file
/// nowhere in particular.
fn folders_going(survey: &Survey, tests: &BTreeSet<String>, each: &BTreeMap<String, String>) -> BTreeMap<String, Option<String>> {
    let mut goes: BTreeMap<String, Option<String>> = each.keys().flat_map(|f| ancestors(f)).map(|folder| (folder, None)).collect();
    let mut seen: BTreeMap<String, BTreeSet<Option<String>>> = BTreeMap::new();
    for file in &survey.files {
        let to = match zone_of(survey, file) {
            Some(zone) => Some(zone),
            None if tests.contains(file) => Some(each.get(file).cloned().unwrap_or_default()),
            None => continue,
        };
        for folder in ancestors(file).into_iter().filter(|folder| goes.contains_key(folder)) {
            seen.entry(folder).or_default().insert(to.clone());
        }
    }
    for (folder, zones) in seen {
        if let [Some(zone)] = zones.into_iter().collect::<Vec<_>>().as_slice() {
            if !zone.is_empty() {
                goes.insert(folder, Some(zone.clone()));
            }
        }
    }
    goes
}

/// The folders holding `file`, widest first, the top of the repository left out.
fn ancestors(file: &str) -> Vec<String> {
    let parts: Vec<&str> = file.split('/').collect();
    (1..parts.len()).map(|n| parts[..n].join("/")).collect()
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
