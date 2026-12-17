//! Reuse a matching inventory or ask its runner for a new listing.
use cjin_cases::RunnerConfig;
use cjin_cases::TestCase;
use cjin_diff::diff_rows;
use cjin_rows::registration_key;
use cjin_rows::Row;
use cjin_rows::{ABSENT, WT};
use cjin_runner::{ListingError, Runner};
use cjin_store::Store;
/// Incomplete listings can only supply pending names and reasons. A source
/// without any known names still blocks recording completion.
#[derive(Default, Debug)]
pub struct Refused {
    /// Every source (`runner:root`) whose listing failed, whether or not any of its tests is known.
    pub failed: Vec<String>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub tracer_fault: bool,
    /// The error of a listing that failed for good (a build that does not compile): listing stopped there. Its source
    /// is among `failed` and its cause among `messages`, so the caller records the failure before it returns this.
    pub fatal: Option<String>,
    /// Every source whose tests were asked for, from a stored listing or by listing it: only these may have a listing's
    /// failure recorded or cleared.
    pub visited: Vec<String>,
}

/// The tests of every runner's roots. A source with a stored inventory whose registration still matches every
/// row is answered from it; any other is listed again and the new inventory recorded. Also returns the sources
/// listed again and a single finding naming ignored tests across all sources. A listing that fails for good (a build
/// that does not compile) fails its source, and the first such error is `Refused::fatal`, which the caller returns once
/// it has recorded the failures; every other source is still asked, so each root the failure stops is recorded too
/// (k14 review). Err only when Jin cannot run (`4:`).
pub fn discover_all<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &dyn Store,
) -> Result<(Vec<TestCase>, Vec<String>, Option<String>, Refused), String> {
    let mut refused = Refused::default();
    let mut tests = Vec::new();
    let mut ignored = std::collections::BTreeSet::new();
    let mut relisted = Vec::new();
    let mut found_stored = std::collections::HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            let matching = matching_inventory(db, &source, current)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    let mut to_list: Vec<(usize, &'a dyn Runner, &RunnerConfig, &str)> = Vec::new();
    let mut slots = 0usize;
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            if found_stored.get(&source).is_some_and(Option::is_none) {
                to_list.push((slots, select(&runner.kind), runner, root.as_str()));
            }
            slots += 1;
        }
    }
    let mut listed_results: Vec<Option<Result<cjin_runner::Discovery, ListingError>>> = (0..slots).map(|_| None).collect();
    if to_list.len() <= 1 {
        for (slot, tool, runner, root) in to_list {
            listed_results[slot] = Some(tool.list(runner, root));
        }
    } else {
        let workers = 8.min(to_list.len());
        let queue = std::sync::Mutex::new(to_list.into_iter());
        let out = std::sync::Mutex::new(listed_results);
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let Some((slot, tool, runner, root)) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                    let res = tool.list(runner, root);
                    out.lock().unwrap_or_else(|e| e.into_inner())[slot] = Some(res);
                });
            }
        });
        listed_results = out.into_inner().unwrap_or_else(|e| e.into_inner());
    }
    let mut slot = 0usize;
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let matching = found_stored.remove(&source).flatten();
            let listed = listed_results[slot].take();
            slot += 1;
            let (ids, excluded) = match matching {
                Some(inventory) => (inventory.tests, inventory.ignored),
                None => {
                    let found = match listed.unwrap_or_else(|| select(&runner.kind).list(runner, root)) {
                        Ok(found) => found,
                        Err(ListingError::Fatal(error)) => {
                            if error.starts_with("4:") { return Err(error); }
                            refused.failed.push(source.clone());
                            refused.messages.push(format!("{source}: {}", error.trim_start_matches("3:")));
                            let cause = gone_files(current, db, &db.inventories_of(&source)?, error);
                            refused.fatal.get_or_insert(cause);
                            continue;
                        }
                        Err(ListingError::Pending { message, tracer_fault, mut tests }) => {
                            refused.failed.push(source.clone());
                            let stored = db.inventories_of(&source)?;
                            let mut known = stored.clone();
                            for folder in enclosing(root) {
                                known.extend(db.inventories_of(&format!("{}:{folder}", runner.name))?);
                            }
                            let diagnosis = gone_files(current, db, &known, message);
                            let reason = if let Some(finding) = diagnosis.strip_prefix("1:") {
                                refused.findings.push(finding.to_owned());
                                finding.to_owned()
                            } else {
                                let reason = format!("{source}: {diagnosis}");
                                refused.messages.push(reason.clone());
                                refused.tracer_fault |= tracer_fault;
                                reason
                            };
                            tests.extend(stored.into_iter().flat_map(|inv| inv.tests));
                            let mut seen = std::collections::BTreeSet::new();
                            refused.pending.extend(tests.iter().filter(|id| seen.insert(*id))
                                .filter_map(|id| TestCase::parse(id, runner)).map(|case| (case, vec![reason.clone()])));
                            continue;
                        }
                    };
                    db.save_inventory(&source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
                    relisted.push(source);
                    (found.tests, found.ignored)
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    let finding = (!ignored.is_empty()).then(|| {
        format!("{} tests are marked ignored and never run: {}", ignored.len(), ignored.into_iter().collect::<Vec<_>>().join(", "))
    });
    Ok((tests, relisted, finding, refused))
}

/// The folders enclosing `root` (a runner root, or a file a listing was narrowed to), nearest first, the top last: an
/// earlier listing made for any of them may have recorded the files `root`'s tests use.
fn enclosing(root: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = root;
    while !at.is_empty() {
        at = at.rsplit_once('/').map_or("", |(up, _)| up);
        out.push(at.to_string());
    }
    out
}

/// Name tests of missing files before the listing error, from the stored listings of the source and of the folders
/// enclosing it, whichever recorded the file. Keep tracer faults separate.
fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory], error: String) -> String {
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if current(row) != ABSENT {
            continue;
        }
        for (test, _) in db.tests_for_paths(&row.name, None).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    if lines.is_empty() {
        error
    } else {
        format!("1:{}\n{error}", lines.join("\n"))
    }
}

/// Selects the first inventory with inputs that still match. An empty registration proves nothing.
pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}
