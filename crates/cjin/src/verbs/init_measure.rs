use super::init_progress::Progress;
use cjin_ting::Ting;
use cjin_zonemap::Survey;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn measure(
    ting: &dyn Ting,
    top: &Path,
    survey: &mut Survey,
    tests: &BTreeSet<String>,
    questions: &[(String, Vec<String>)],
    progress: &Progress,
) -> Result<Vec<String>, String> {
    let zone_of = |file: &String| survey.zones.iter().any(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, file)));
    let loose: BTreeSet<String> = tests.iter().filter(|f| !zone_of(f)).cloned().collect();
    let mut kinds = BTreeSet::new();
    let mut used = BTreeMap::new();
    for zone in &survey.zones {
        let inside = |file: &String| zone.paths.iter().any(|p| cjin_cases::path_within(p, file));
        let own: Vec<String> = survey.files.iter().filter(|f| inside(f)).cloned().collect();
        let among = questions.iter().find(|(name, _)| name == &zone.name)
            .map(|(_, paths)| paths.as_slice()).unwrap_or_default();
        let calls = cjin_ting_cli::path_globs(among).len();
        progress.allow(calls)?;
        let reach = ting.dependents(&own, among).map_err(|e| format!("3:{e}"))?;
        progress.asked(calls);
        let stops = reach.stops();
        if !stops.is_empty() {
            return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync {}, then cjin init again.", stops.join("; "), top.display()));
        }
        kinds.extend(reach.notes.iter().map(|note| note.kind.clone()));
        let counts = |f: &String| !inside(f) && (loose.contains(f) || zone_of(f));
        used.insert(zone.name.clone(), reach.tests.into_keys().filter(counts).collect());
    }
    survey.used = used;
    Ok((!kinds.is_empty()).then(|| format!("Ting marks its answers incomplete ({}), so a use it could not bind is missing and \
        one it bound by name only may be counted", kinds.into_iter().collect::<Vec<_>>().join(", "))).into_iter().collect())
}
