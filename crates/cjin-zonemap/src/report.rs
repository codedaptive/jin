//! What `cjin init` prints (ruling 46): the map, the reach between zones worst first, then the steps.
use crate::advice::{names, plural};
use crate::reach::{ruled_out, zone_of};
use crate::{advice, reaches, Survey};

/// The report of `survey`: the map; for each pair of zones where one reaches into the other, how much and through
/// which files, worst first, after a line saying exactly what was measured; then numbered steps (which pairs to
/// consider merging and why, the zones those merges make, how a merge or a split is written in `jin.toml`, what to
/// leave alone, and the commands that check the result).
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
    let reaches = reaches(survey);
    out.push_str("\nHow far each zone reaches into another, worst first\n");
    out.push_str("  Measured: for each zone B, Ting (ccting affected --depth 1) listed the files outside B that use a file of B \
        directly, through one edge of its dependency graph. \"A -> B: n of m files\" counts the files of A among them, out \
        of all of A's files; \"tests\" counts those that declare a zone level. Code that reaches B only through other \
        files is not counted.\n");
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
        let tests = if reach.tests.is_empty() { String::new() } else { format!(", {} test{}", reach.tests.len(), plural(reach.tests.len())) };
        out.push_str(&format!("  {}. {} -> {}: {} of {total} files{tests}: {}\n", n + 1, reach.from, reach.into, reach.files.len(), names(&reach.files, 3)));
    }
    let zones = survey.zones.len();
    let pairs = zones * zones.saturating_sub(1);
    if reaches.is_empty() {
        out.push_str("  No zone uses another zone's files directly.\n");
    }
    out.push_str(&format!("  {} of the {pairs} ordered pairs of zones do not reach each other.\n", pairs - reaches.len()));
    out.push_str(&steps(survey, &reaches));
    out
}

fn steps(survey: &Survey, reaches: &[crate::Reach]) -> String {
    let advice = advice(survey, reaches);
    let above = survey.above.first().cloned().unwrap_or_else(|| "<level>".into());
    let mut out = String::from("\nWhat to do next\n");
    if advice.merges.is_empty() {
        out.push_str("  1. No pair needs merging: no zone's own tests use another zone's code, and no two zones use each other.\n");
    } else {
        out.push_str(&format!("  1. Consider merging these {} pairs:\n", advice.merges.len()));
        for (a, b, why) in &advice.merges {
            out.push_str(&format!("     - {a} and {b}: {}\n", why.join(" ")));
        }
        out.push_str(&format!("  2. Taken together, those merges make {} zones (each named after the member the others reach into most):\n", advice.groups.len()));
        for (name, members) in &advice.groups {
            out.push_str(&format!("     - {name}: {}\n", members.join(", ")));
        }
    }
    let example = advice.groups.first().map(|(name, members)| {
        let paths: Vec<String> = members.iter().flat_map(|m| survey.zones.iter().filter(move |z| &z.name == m)).flat_map(|z| z.paths.iter())
            .map(|p| format!("{p:?}")).collect();
        let gone: Vec<&str> = members.iter().filter(|m| *m != name).map(String::as_str).collect();
        format!("       [[zone]]\n       name = {name:?}\n       paths = [{}]\n     and delete the [[zone]] tables named {}.\n",
            paths.join(", "), gone.join(", "))
    });
    let n = if advice.merges.is_empty() { 2 } else { 3 };
    out.push_str(&format!("  {n}. To merge zones in jin.toml, keep one [[zone]] table, list every merged zone's paths in it, and \
        delete the others' tables. A zone's name is yours to choose.{}\n", if example.is_some() { " For the first zone above:" } else { "" }));
    if let Some(example) = example {
        out.push_str(&example);
    }
    out.push_str("     To split a zone, write two [[zone]] tables, each with its own paths; a path belongs to one zone only.\n");
    out.push_str(&format!("  {}. Leave the other {} pairs alone: there one zone's product code uses another's, which is what zones \
        are for. Jin trusts the used zone's receipt, and the tests above the zones ({above}) that reach it run again when it \
        changes.{}\n", n + 1, advice.alone.len(),
        advice.alone.first().map(|r| format!(" The worst of them: {} -> {} ({} files).", r.from, r.into, r.files.len())).unwrap_or_default()));
    out.push_str(&format!("  {}. Check the result: run cjin init again (once jin.toml has zones it changes nothing and prints this \
        report from them) until step 1 lists no pair you mean to merge; then cjin prove --level {above} --plan shows what a \
        proof would run.\n", n + 2));
    out
}
