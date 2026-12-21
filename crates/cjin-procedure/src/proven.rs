use cjin_discovery::MissingStore;
use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::failing::failing;
use crate::holds::broken;
use crate::scope::Scope;
use crate::{Ask, World};
use cjin_nodes::ROOT;
use cjin_report::Report;

pub fn proven(world: &World, level: &str, zone: Option<&str>, report: &mut Report) -> Result<(), String> {
    let started = std::time::Instant::now();
    proven_on_clock(world, level, zone, report, &move || started.elapsed())
}

pub fn proven_on_clock(
    world: &World, level: &str, zone: Option<&str>, report: &mut Report,
    clock: &(dyn Fn() -> std::time::Duration + Sync),
) -> Result<(), String> {
    cjin_runner::set_limits(world.config.limits.test, world.config.limits.build);
    let missing = MissingStore::new(world.store);
    let bounded = BoundedRows::new(world.rows, clock, CHECK_BUDGET);
    let world = &World { store: &missing, rows: &bounded, ..*world };
    let result = check_receipts(world, &missing, level, zone, report, &bounded);
    report.check_deadline = bounded.deadline();
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    result
}

fn check_receipts(
    world: &World, store: &MissingStore, level: &str, zone: Option<&str>, report: &mut Report, bounded: &BoundedRows<'_>,
) -> Result<(), String> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), full: true, ..Ask::default() };
    let scope = Scope::for_receipts(world, store, &ask)?;
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = crate::failing::unsettled(world, &scope)?;
    unsettled.retain(|test| !ignored.contains(test));
    let mut nodes: Vec<(String, &Vec<String>)> = scope.zones.iter().map(|z| (z.clone(), &scope.zone_levels)).collect();
    if scope.root {
        nodes.push((ROOT.to_string(), &scope.repo_levels));
    }
    let mut missing = 0;
    let mut unlistable = Vec::new();
    let (present, _) = crate::split_roots::split_roots(&world.config.runners, &scope.left_out, &scope.left_out_folders);
    for (id, asked) in &nodes {
        let (code, now) = scope.code(id);
        for runner in &present {
            for root in runner.roots.iter().filter(|root| scope.overlaps(id, &root.path)) {
                let source = format!("{}:{}", runner.name, root.path);
                if let Some(why) = crate::listing_failed::listing_failed(world.store, &scope, &source)? {
                    unlistable.push(format!("{id}: its tests cannot be known: the last listing of {source} failed for the files it \
                        holds now ({why}). Fix what stopped it, then prove."));
                }
            }
        }
        for word in asked.iter() {
            bounded.at(id, word);
            let receipt = world.store.receipt_for(id, word, &code).map_err(|e| format!("4:{e}"))?;
            let mut why = match &receipt {
                Some(receipt) => broken(world, store, receipt)?.or_else(|| {
                    let left = crate::left_by::left_by(receipt, &now);
                    (!left.is_empty()).then(|| format!("left out tests in {}", left.join(", ")))
                }).map(|why| format!(": its receipt no longer holds ({why})")),
                None => Some(" has no receipt for its code".to_string()),
            };
            if why.is_none() {
                let changed = scope.changed.get(&(id.clone(), word.clone())).cloned().unwrap_or_default();
                let failed = failing(world, &scope, id, word, &changed, &unsettled)?;
                if let Some((test, outcome)) = failed.first() {
                    let more = if failed.len() > 1 { format!(" and {} more", failed.len() - 1) } else { String::new() };
                    why = Some(format!(": {test}{more} has a stored {outcome} for the code now"));
                } else if let Some(partial) = receipt.as_ref().filter(|r| !r.complete) {
                    let picked = crate::select::select(world, &scope, id, word, &changed, None, &ignored, false, &mut Vec::new())?;
                    let unheld = crate::unheld_picks::unheld_picks(&world.config.runners, partial, &picked, |f| crate::test_pick::test_pick(&scope, f));
                    if let Some(first) = unheld.first() {
                        why = Some(format!(": its receipt holds only the tests it holds, and {first} is new, changed or reached"));
                    }
                }
            }
            match (receipt, why) {
                (Some(receipt), None) => {
                    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
                    report.receipts.push(format!("{id} {word}: receipt {} holds ({stands}, {} tests).", &receipt.id()[..12], receipt.tests.len()));
                    report.held += receipt.tests.len();
                    report.inventory += receipt.tests.len();
                }
                (_, why) => {
                    missing += 1;
                    let why = why.unwrap_or_default();
                    report.findings.push(format!("not proven: {id} {word}{why}. prove --level {word} proves it."));
                }
            }
        }
    }
    report.exit = i32::from(missing > 0 || !unlistable.is_empty());
    for line in unlistable {
        if !report.findings.contains(&line) {
            report.findings.push(line);
        }
    }
    Ok(())
}
