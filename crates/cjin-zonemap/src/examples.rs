//! The merge and the split of zones, written out as `jin.toml` tables (ruling 46).
use crate::Survey;

/// The merge written out: for the first group of merges, or, with none advised, for the first two zones as an example
/// only, or with fewer than two zones, for two placeholder zones.
pub(crate) fn merge_example(survey: &Survey, groups: &[(String, Vec<String>)]) -> String {
    let (name, members, lead) = match groups.first() {
        Some((name, members)) => (name.clone(), members.clone(), "For the first group above, write:".to_string()),
        None if survey.zones.len() >= 2 => {
            let (a, b) = (&survey.zones[0].name, &survey.zones[1].name);
            (a.clone(), vec![a.clone(), b.clone()], format!("For example (no merge is advised), merging {a} and {b} is written:"))
        }
        None => {
            return "     For example (there are fewer than two zones, so nothing is merged here), merging zones first and second \
                is written:\n       [[zone]]\n       name = \"first\"\n       paths = [\"<folder one>\", \"<folder two>\"]\n     and delete \
                the [[zone]] table named second.\n".to_string();
        }
    };
    let paths: Vec<String> = members.iter().flat_map(|m| survey.zones.iter().filter(move |z| &z.name == m)).flat_map(|z| z.paths.iter())
        .map(|p| format!("{p:?}")).collect();
    let gone: Vec<&str> = members.iter().filter(|m| **m != name).map(String::as_str).collect();
    format!("     {lead}\n       [[zone]]\n       name = {name:?}\n       paths = [{}]\n     and delete the [[zone]] tables named {}.\n",
        paths.join(", "), gone.join(", "))
}

/// The split written out, as an example, never separating code from the tests placed with it (ruling 90): the first
/// zone holding two paths that each hold code, and no path of tests alone, gets one table per path; otherwise the first
/// zone with no path of tests alone whose path holds two folders, each with code, gets one table per folder. Code is a
/// file that is no test file, lies in no test-only build unit, has no test in its folder or below it, and lies under no
/// folder holding tests (directly, or test-named with tests below it): fixtures and helpers under a tests folder belong
/// with the tests.
pub(crate) fn split_example(survey: &Survey) -> String {
    let table = |name: &str, paths: &[String]| {
        let paths: Vec<String> = paths.iter().map(|p| format!("{p:?}")).collect();
        format!("       [[zone]]\n       name = {name:?}\n       paths = [{}]\n", paths.join(", "))
    };
    let with_tests: std::collections::BTreeSet<&str> = survey.tests.iter()
        .flat_map(|t| t.match_indices('/').map(move |(at, _)| &t[..at]).chain([""])).collect();
    let beside_tests: std::collections::BTreeSet<&str> = survey.tests.iter().map(|t| t.rsplit_once('/').map_or("", |(folder, _)| folder)).collect();
    let of_tests = |folder: &str| beside_tests.contains(folder) || with_tests.contains(folder) && test_named(folder);
    let code = |path: &str, f: &str| !survey.tests.contains(f)
        && !survey.test_units.iter().any(|u| cjin_cases::path_within(u, f))
        && !with_tests.contains(f.rsplit_once('/').map_or("", |(folder, _)| folder))
        && !f.match_indices('/').map(|(at, _)| &f[..at]).filter(|folder| cjin_cases::path_within(path, folder)).any(of_tests);
    let holds_code = |path: &str| survey.files.iter().any(|f| cjin_cases::path_within(path, f) && code(path, f));
    let whole = |zone: &&cjin_cases::ZoneConfig| zone.paths.iter().all(|p| holds_code(p));
    if let Some(zone) = survey.zones.iter().filter(whole).find(|z| z.paths.len() >= 2) {
        let (first, rest) = zone.paths.split_at(1);
        return format!("     For example, splitting {} by its paths is written:\n{}{}     in place of its one table.\n", zone.name,
            table(&format!("{}-1", zone.name), first), table(&format!("{}-2", zone.name), rest));
    }
    for zone in survey.zones.iter().filter(whole) {
        let path = &zone.paths[0];
        let folders: std::collections::BTreeSet<String> = survey.files.iter()
            .filter_map(|f| f.strip_prefix(&format!("{path}/"))?.split_once('/').map(|(folder, _)| format!("{path}/{folder}")))
            .collect();
        if folders.iter().any(|folder| !holds_code(folder)) {
            continue;
        }
        let folders: Vec<String> = folders.into_iter().collect();
        if folders.len() >= 2 {
            let (first, rest) = folders.split_at(1);
            let named = |p: &String| p.rsplit('/').next().unwrap_or(p).to_string();
            return format!("     For example, splitting {} by its folders is written:\n{}{}     in place of its one table (files directly in {path} \
                would then lie in no zone; list them in one of the two).\n", zone.name,
                table(&format!("{}-{}", zone.name, named(&first[0])), first), table(&format!("{}-{}", zone.name, named(&rest[0])), rest));
        }
    }
    format!("     For example:\n{}{}", table("first", &["<folder one>".to_string()]), table("second", &["<folder two>".to_string()]))
}

/// Whether a folder's own name marks it as a test directory (when it holds tests below it).
fn test_named(folder: &str) -> bool {
    let name = folder.rsplit('/').next().unwrap_or(folder);
    matches!(name, "test" | "tests" | "Test" | "Tests" | "spec" | "specs" | "__tests__")
        || name.ends_with("Tests")
        || name.ends_with("_tests")
}
