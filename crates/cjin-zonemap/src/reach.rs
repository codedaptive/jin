//! How far one zone reaches into another.
use crate::Survey;
use std::collections::BTreeMap;

/// Zone `from` reaching into zone `into`: the files of `from` that use a file of `into` directly, and those of them
/// that are test files (listed by a runner, or declaring a level).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    pub from: String,
    pub into: String,
    pub files: Vec<String>,
    pub tests: Vec<String>,
}

/// Every pair of zones where one reaches into the other, worst first: most files, then most tests, then by names.
/// A file is placed in the zone whose declared paths hold it (the narrowest). A use the build units rule out (the
/// file's unit depends on no unit of the zone it uses) is not counted.
pub fn reaches(survey: &Survey) -> Vec<Reach> {
    let mut pairs: BTreeMap<(String, String), Reach> = BTreeMap::new();
    for (into, users) in &survey.used {
        for file in users {
            let Some(from) = zone_of(survey, file) else { continue };
            if from == *into || !possible(survey, file, into) {
                continue;
            }
            let reach = pairs.entry((from.clone(), into.clone()))
                .or_insert_with(|| Reach { from: from.clone(), into: into.clone(), files: Vec::new(), tests: Vec::new() });
            reach.files.push(file.clone());
            if survey.tests.contains(file) || survey.zone_tests.contains_key(file) {
                reach.tests.push(file.clone());
            }
        }
    }
    let mut out: Vec<Reach> = pairs.into_values().collect();
    out.sort_by(|a, b| b.files.len().cmp(&a.files.len()).then(b.tests.len().cmp(&a.tests.len()))
        .then(a.from.cmp(&b.from)).then(a.into.cmp(&b.into)));
    out
}

/// The zone of `survey` whose declared paths hold `file`, the narrowest when paths nest.
pub(crate) fn zone_of(survey: &Survey, file: &str) -> Option<String> {
    survey.zones.iter()
        .filter_map(|z| z.paths.iter().map(|p| p.trim_end_matches('/'))
            .filter(|p| file == *p || file.strip_prefix(*p).is_some_and(|rest| rest.starts_with('/'))).map(str::len).max()
            .map(|n| (n, &z.name)))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(a.1)))
        .map(|(_, name)| name.clone())
}

/// Whether `file` can use code of zone `into` as its build unit says: true when the unit holding `file` does not list
/// what it depends on, when no unit lies in `into`, or when it is or depends on a unit that does.
pub(crate) fn possible(survey: &Survey, file: &str, into: &str) -> bool {
    let inside = |path: &str, folder: &str| folder.is_empty() || path == folder || path.strip_prefix(folder).is_some_and(|r| r.starts_with('/'));
    let Some((folder, deps)) = survey.units.iter().filter(|(f, _)| inside(file, f)).max_by_key(|(f, _)| f.len()) else { return true };
    let Some(deps) = deps else { return true };
    let Some(zone) = survey.zones.iter().find(|z| z.name == into) else { return true };
    let used: Vec<&String> = survey.units.iter().map(|(f, _)| f)
        .filter(|f| !f.is_empty() && zone.paths.iter().any(|p| inside(f, p) || inside(p, f))).collect();
    used.is_empty() || used.iter().any(|f| *f == folder || deps.contains(f))
}

/// How many uses Ting reported that the build units rule out.
pub(crate) fn ruled_out(survey: &Survey) -> usize {
    survey.used.iter().map(|(into, users)| users.iter()
        .filter(|f| zone_of(survey, f).is_some_and(|from| from != *into) && !possible(survey, f, into)).count()).sum()
}
