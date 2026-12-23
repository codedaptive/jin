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
    let missing = MissingStore::on_clock(world.store, clock);
    let bounded = BoundedRows::new(world.rows, clock, CHECK_BUDGET);
    let world = &World { store: &missing, rows: &bounded, ..*world };
    let result = check_receipts(world, level, zone, report, &bounded);
    if let Some(met) = missing.unusable_at() {
        report.add_slower_path(cjin_report::SlowerReason::StoreUnusable, met);
    }
    if let Some(met) = bounded.fired_at() {
        report.add_slower_path(cjin_report::SlowerReason::CheckDeadline, met);
    }
    report.check_deadline = bounded.deadline();
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    result
}

fn check_receipts(
    world: &World, level: &str, zone: Option<&str>, report: &mut Report, bounded: &BoundedRows<'_>,
) -> Result<(), String> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), full: true, ..Ask::default() };
    let scope = Scope::for_receipts(world, &ask)?;
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = crate::failing::unsettled(world, &scope)?;
    unsettled.retain(|test| !ignored.contains(test));
    let mut nodes: Vec<(String, &Vec<String>)> = scope.zones.iter().map(|z| (z.clone(), &scope.zone_levels)).collect();
    if scope.root {
        nodes.push((ROOT.to_string(), &scope.repo_levels));
    }
    let mut missing = 0;
    let (present, _) = crate::split_roots::split_roots(&world.config.runners, &scope.left_out, &scope.left_out_folders);
    let failures = crate::unlistable_nodes::unlistable_nodes(
        world.store, &scope.states, &scope.left_out, &scope.left_out_folders, &present,
        nodes.iter().map(|(id, _)| id.as_str()), &|id, root| scope.overlaps(id, root), &Default::default(),
    )?;
    let mut unlistable = Vec::new();
    for (id, asked) in &nodes {
        let (code, now) = scope.code(id);
        for (source, why) in failures.get(id).into_iter().flatten() {
            unlistable.push(crate::unlistable_finding::unlistable_finding(id, source, why));
        }
        for word in asked.iter() {
            bounded.at(id, word);
            let receipt = world.store.receipt_for(id, word, &code).map_err(|e| format!("4:{e}"))?;
            let mut why = match &receipt {
                Some(receipt) => broken(world, receipt)?.or_else(|| {
                    let left = crate::left_by::left_by(receipt, &now);
                    (!left.is_empty()).then(|| format!("left out tests in {}", left.join(", ")))
                }).map(|why| format!(": its receipt no longer holds ({why})")),
                None => Some(" has no receipt for its code".to_string()),
            };
            if why.is_none() {
                let changed = scope.changed.get(&(id.clone(), word.clone())).cloned().unwrap_or_default();
                let failed = failing(world, &scope, id, word, &changed, &unsettled)?;
                if let Some((test, outcome)) = failed.first() {
                    let more = cjin_cases::and_more(&failed, 1).map_or_else(String::new, |m| format!(" {m}"));
                    why = Some(format!(": {test}{more} has a stored {outcome} for the code now"));
                }
            }
            let why = match (receipt, why) {
                (Some(receipt), None) if receipt.complete => {
                    report.receipts.push(format!("{id} {word}: receipt {} holds (every test, {} tests).", &receipt.id()[..12], receipt.tests.len()));
                    report.held += receipt.tests.len();
                    report.inventory += receipt.tests.len();
                    continue;
                }
                (Some(receipt), None) => format!(
                    ": its receipt {} is partial: it holds {} tests; the rest are not proven",
                    &receipt.id()[..12], receipt.tests.len(),
                ),
                (_, why) => why.unwrap_or_default(),
            };
            missing += 1;
            report.findings.push(format!("not proven: {id} {word}{why}. prove --level {word} proves it."));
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
