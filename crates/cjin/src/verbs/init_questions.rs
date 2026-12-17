use cjin_zonemap::Survey;
use std::collections::BTreeSet;

pub(crate) fn questions(survey: &Survey, tests: &BTreeSet<String>) -> (Vec<(String, Vec<String>)>, usize) {
    let zone_of = |file: &String| survey.zones.iter().any(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, file)));
    let loose = tests.iter().filter(|f| !zone_of(f));
    let zoned = survey.files.iter().filter(|f| zone_of(f));
    let loose_folders = super::init_own::folders(loose, zoned);
    let mut questions = Vec::new();
    let mut calls = 0;
    for zone in &survey.zones {
        let mut among: Vec<String> = survey.zones.iter().filter(|z| z.name != zone.name)
            .flat_map(|z| z.paths.iter().cloned()).collect();
        among.extend(loose_folders.iter().cloned());
        calls += cjin_ting_cli::path_globs(&among).len();
        questions.push((zone.name.clone(), among));
    }
    (questions, calls)
}
