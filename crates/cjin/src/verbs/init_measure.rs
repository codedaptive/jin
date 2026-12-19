use super::init_progress::Progress;
use super::init_zoned::zoned;
use super::zone_code::zone_code;
use cjin_ting::Ting;
use cjin_zonemap::Survey;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn measure(
    ting: &dyn Ting,
    top: &Path,
    left_out: &BTreeSet<String>,
    survey: &mut Survey,
    tests: &BTreeSet<String>,
    questions: &[(String, Vec<String>)],
    progress: &Progress,
) -> Result<Vec<String>, String> {
    progress.limit(super::init_ceiling::ceiling(questions));
    let loose: BTreeSet<String> = tests.iter().filter(|f| !zoned(&survey.zones, f)).cloned().collect();
    let mut kinds = BTreeSet::new();
    let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut uncertain: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, among) in questions {
        let Some(zone) = survey.zones.iter().find(|z| &z.name == name) else { continue };
        let inside = |file: &String| zone.paths.iter().any(|p| cjin_cases::path_within(p, file));
        let own = zone_code(&zone.paths, &survey.files, tests);
        if own.is_empty() || among.is_empty() {
            continue;
        }
        let calls = cjin_ting_cli::path_globs(among).len();
        progress.allow(calls)?;
        let reach = ting.dependents(&own, among).map_err(crate::ting_refusal::ting_refusal)?;
        progress.asked(calls);
        if let Some(why) = reach.not_ready(left_out) {
            return Err(format!("3:Ting's answer cannot be used ({why}). Run ccting sync {}, then cjin init again.", top.display()));
        }
        kinds.extend(reach.notes.iter().filter(|note| note.kind != "stale").map(|note| note.kind.clone()));
        let counts = |f: &String| !inside(f) && (loose.contains(f) || zoned(&survey.zones, f));
        let (sure, name_only) = super::split_uses::split_uses(reach);
        used.entry(name.clone()).or_default().extend(sure.into_iter().filter(counts));
        uncertain.entry(name.clone()).or_default().extend(name_only.into_iter().filter(counts));
    }
    add_target_uses(survey, tests, &mut used, &mut uncertain);
    survey.used = used;
    survey.uncertain = uncertain;
    Ok((!kinds.is_empty()).then(|| format!("Ting marks its answers incomplete ({}), so a use it could not bind is missing and \
        one it bound by name only is shown apart and counts toward no advice", kinds.into_iter().collect::<Vec<_>>().join(", "))).into_iter().collect())
}

fn add_target_uses(
    survey: &Survey,
    tests: &BTreeSet<String>,
    used: &mut BTreeMap<String, BTreeSet<String>>,
    uncertain: &mut BTreeMap<String, BTreeSet<String>>,
) {
    for file in tests {
        for name in cjin_zonemap::target_zones(survey, file) {
            if survey.zones.iter().filter(|z| z.name == name)
                .any(|z| z.paths.iter().any(|path| cjin_cases::path_within(path, file))) {
                continue;
            }
            if let Some(users) = uncertain.get_mut(&name) {
                users.remove(file);
            }
            used.entry(name).or_default().insert(file.clone());
        }
    }
}
