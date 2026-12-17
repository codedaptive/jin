//! What `cjin init` prints (ruling 46): the map, the reach between zones worst first, then the steps.
use crate::advice::plural;
use crate::examples::{merge_example, split_example};
use crate::is_test::is_test;
use crate::reach::{ruled_out, zone_of};
use crate::{advice, reaches, Survey};

pub fn report(survey: &Survey) -> String {
    let mut out = String::from("The zone map (jin.toml)\n");
    for line in &survey.done {
        out.push_str(&format!("  {line}\n"));
    }
    let mut unzoned = 0;
    let mut counts: std::collections::BTreeMap<String, (usize, usize)> = std::collections::BTreeMap::new();
    for file in &survey.files {
        match zone_of(survey, file) {
            Some(zone) => {
                let count = counts.entry(zone).or_default();
                count.0 += 1;
                count.1 += usize::from(survey.zone_tests.contains_key(file));
            }
            None => unzoned += 1,
        }
    }
    for zone in &survey.zones {
        let (files, tests) = counts.get(&zone.name).copied().unwrap_or_default();
        out.push_str(&format!("  {}: {} ({files} files, {tests} declaring a zone level)\n", zone.name, zone.paths.join(", ")));
    }
    out.push_str(&format!("  {unzoned} files lie in no zone; they belong to the repository node.\n"));
    let mut units: Vec<(String, String)> = survey.units.iter()
        .map(|(folder, _)| (folder.clone(), survey.names.get(folder).cloned().unwrap_or_else(|| folder.rsplit('/').next().unwrap_or(folder).to_string())))
        .collect();
    units.extend(survey.names.iter().filter(|(folder, _)| !survey.units.iter().any(|(f, _)| f == *folder)).map(|(f, n)| (f.clone(), n.clone())));
    units.sort();
    out.push_str(&format!("  The build units the runners list ({}), each with the zone that holds it:\n", units.len()));
    for (folder, name) in &units {
        let place = if folder.is_empty() { "the repository's top" } else { folder.as_str() };
        let zone = match zone_of(survey, folder) {
            Some(zone) => format!("in zone {zone}"),
            None if folder.is_empty() => "in no zone: it holds every zone; each file belongs to the zone holding it, the rest to the repository node".to_string(),
            None => "in no zone: its files belong to the repository node".to_string(),
        };
        out.push_str(&format!("    {name} ({place}): {zone}\n"));
    }
    let reaches = reaches(survey);
    out.push_str("\nHow far each zone reaches into another, worst first\n");
    out.push_str("  Measured: for each zone B, Ting (ccting affected --depth 1) listed the files outside B that use a file of B \
        directly, through one edge of its dependency graph. \"A -> B: n of m files\" counts the files of A among them, out \
        of all of A's files; \"tests\" counts the test files among them, whether they declare a level or not. Code that reaches B only through other \
        files is not counted. Files Ting bound by name only (its uncertain uses) are counted apart and count toward no advice below.\n");
    let notes = if survey.notes.is_empty() { "none".to_string() } else { survey.notes.join("; ") };
    out.push_str(&format!("  Ting's notes on its answers: {notes}.\n"));
    let ruled = ruled_out(survey);
    if ruled > 0 {
        out.push_str(&format!("  Left out: {ruled} uses Ting reported from a file whose package does not depend on the package \
            it would use; the packages' own dependency lists (cargo metadata) rule them out as names Ting bound to the wrong \
            code.\n"));
    }
    for (n, reach) in reaches.iter().enumerate() {
        let total = counts.get(&reach.from).map_or(0, |c| c.0);
        write_pair(&mut out, survey, reach, n + 1, total);
    }
    let zones = survey.zones.len();
    let pairs = zones * zones.saturating_sub(1);
    let measured = reaches.iter().filter(|r| !r.files.is_empty()).count();
    if measured == 0 {
        out.push_str("  No zone uses another zone's files directly.\n");
    }
    out.push_str(&format!("  {} of the {pairs} ordered pairs of zones do not reach each other.\n", pairs - measured));
    out.push_str(&steps(survey, &reaches));
    out
}

fn write_pair(out: &mut String, survey: &Survey, reach: &crate::Reach, n: usize, total: usize) {
    let tests = if reach.tests.is_empty() { String::new() } else { format!(", {} test{}", reach.tests.len(), plural(reach.tests.len())) };
    out.push_str(&format!("  {n}. {} -> {}: {} of {total} files{tests}", reach.from, reach.into, reach.files.len()));
    if !reach.uncertain.is_empty() {
        out.push_str(&format!("; {} more bound by name only", reach.uncertain.len()));
    }
    out.push_str(":\n");
    for file in &reach.files {
        let test = if reach.tests.contains(file) { " (test)" } else { "" };
        out.push_str(&format!("       {file}{test}\n"));
    }
    for file in &reach.uncertain {
        let test = if is_test(survey, file) { " (test)" } else { "" };
        out.push_str(&format!("       {file}{test} (bound by name only)\n"));
    }
}

fn steps(survey: &Survey, reaches: &[crate::Reach]) -> String {
    let advice = advice(survey, reaches);
    let above = survey.above.first().cloned().unwrap_or_else(|| "<level>".into());
    let sizes = crate::advice::sizes(survey);
    let total = survey.files.len();
    let mut out = String::from("\nWhat to do next\n");
    let mut n = 1;
    if advice.merges.is_empty() {
        out.push_str(&format!("  {n}. No pair needs merging: no two zones' code (tests aside) uses each other.\n"));
    } else {
        out.push_str(&format!("  {n}. Merge these {} pairs: each zone's code uses the other's, so they cannot be tested apart.\n", advice.merges.len()));
        for (a, b, why) in &advice.merges {
            out.push_str(&format!("     - {a} and {b}: {}\n", why.join(" ")));
        }
        n += 1;
        out.push_str(&format!("  {n}. Taken together, those merges make {} zones (each named after the member the others reach into most):\n", advice.groups.len()));
        for (name, members) in &advice.groups {
            let size: usize = members.iter().map(|m| sizes.get(m).copied().unwrap_or(0)).sum();
            out.push_str(&format!("     - {name}: {}, one zone of {size} files{}\n", members.join(", "), crate::advice::warning(size, total)));
        }
    }
    if !advice.tests.is_empty() {
        n += 1;
        out.push_str(&format!("  {n}. Test files that use another zone's code ({} pairs). Merging the zones is not the fix: one zone's \
            code using another's is ordinary layering.\n", advice.tests.len()));
        for (_, line) in &advice.tests {
            out.push_str(&format!("     - {line}\n"));
        }
    }
    n += 1;
    out.push_str(&format!("  {n}. To merge zones in jin.toml, keep one [[zone]] table, list every merged zone's paths in it, and \
        delete the others' tables. A zone's name is yours to choose.\n"));
    out.push_str(&merge_example(survey, &advice.groups));
    out.push_str("     To split a zone, write two [[zone]] tables in place of its one, each with its own paths; a path belongs \
        to one zone only, and a file under none of the paths belongs to the repository node.\n");
    out.push_str(&split_example(survey));
    out.push_str(&format!("  {}. Leave the other {} pairs alone: there one zone's product code uses another's, which is what zones \
        are for. Jin trusts the used zone's receipt, and the tests above the zones ({above}) that reach it run again when it \
        changes.{}\n", n + 1, advice.alone.len(),
        advice.alone.first().map(|r| format!(" The worst of them: {} -> {} ({} files).", r.from, r.into, r.files.len())).unwrap_or_default()));
    out.push_str(&format!("  {}. Check the result: run cjin init again (once jin.toml has zones it changes nothing and prints this \
        report from them) until step 1 lists no pair you mean to merge; then cjin prove --level {above} --plan shows what a \
        proof would run.\n", n + 2));
    out
}
