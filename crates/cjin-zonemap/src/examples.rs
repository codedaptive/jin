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

/// The split written out, as an example: the first zone holding two paths gets one table per path; otherwise the
/// first zone whose path holds two folders with files gets one table per folder.
pub(crate) fn split_example(survey: &Survey) -> String {
    let table = |name: &str, paths: &[String]| {
        let paths: Vec<String> = paths.iter().map(|p| format!("{p:?}")).collect();
        format!("       [[zone]]\n       name = {name:?}\n       paths = [{}]\n", paths.join(", "))
    };
    if let Some(zone) = survey.zones.iter().find(|z| z.paths.len() >= 2) {
        let (first, rest) = zone.paths.split_at(1);
        return format!("     For example, splitting {} by its paths is written:\n{}{}     in place of its one table.\n", zone.name,
            table(&format!("{}-1", zone.name), first), table(&format!("{}-2", zone.name), rest));
    }
    for zone in &survey.zones {
        let path = &zone.paths[0];
        let folders: std::collections::BTreeSet<String> = survey.files.iter()
            .filter_map(|f| f.strip_prefix(&format!("{path}/"))?.split_once('/').map(|(folder, _)| format!("{path}/{folder}")))
            .collect();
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
