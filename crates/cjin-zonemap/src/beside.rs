//! Test files that sit beside the code (ruling 56) and test files that declare no level (ruling 55): what each was
//! measured to use, where it belongs, and the line it needs.
use crate::reach::zone_of;
use crate::Survey;
use std::collections::{BTreeMap, BTreeSet};

/// The zones other than its own whose code `file` was measured to use: Ting's direct uses (`survey.used`), and, for a
/// file of a build unit that lists what it depends on as a test unit (a Swift test target), the zones of those units
/// (`by_unit`, by the unit's folder).
pub fn zones_used(survey: &Survey, file: &str, by_unit: &BTreeMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let own = zone_of(survey, file);
    let mut zones: BTreeSet<String> = survey.used.iter().filter(|(_, users)| users.contains(file)).map(|(zone, _)| zone.clone()).collect();
    for (folder, used) in by_unit {
        if cjin_cases::path_within(folder, file) {
            zones.extend(used.iter().cloned());
        }
    }
    zones.retain(|z| Some(z) != own.as_ref());
    zones
}

/// Where each test file of `tests` that lies in no zone goes: into the one zone it was measured to use, as the path
/// `path_of` gives it (the file, or its build unit's folder), or, when it uses several zones or none, left outside the
/// zones, with those zones. Placements come once per path.
pub fn placements(survey: &Survey, tests: &BTreeSet<String>, by_unit: &BTreeMap<String, BTreeSet<String>>,
    path_of: impl Fn(&str) -> String) -> (Vec<(String, String)>, Vec<(String, Vec<String>)>) {
    let mut placed: BTreeSet<(String, String)> = BTreeSet::new();
    let mut outside = Vec::new();
    for file in tests.iter().filter(|f| zone_of(survey, f).is_none()) {
        let used = zones_used(survey, file, by_unit);
        if used.len() == 1 {
            placed.insert((used.into_iter().next().unwrap_or_default(), path_of(file)));
        } else {
            outside.push((file.clone(), used.into_iter().collect()));
        }
    }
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

/// The level `file` is proposed at: the lowest level when it lies in a zone (or is placed in one, `placed`) and was
/// measured to use no other zone's code; otherwise `above`, the first level above the zones.
pub fn proposed_level<'a>(survey: &Survey, file: &str, by_unit: &BTreeMap<String, BTreeSet<String>>, placed: bool, lowest: &'a str,
    above: &'a str) -> &'a str {
    let zoned = placed || zone_of(survey, file).is_some();
    if zoned && zones_used(survey, file, by_unit).len() <= usize::from(placed) {
        lowest
    } else {
        above
    }
}
