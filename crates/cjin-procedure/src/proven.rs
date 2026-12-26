use cjin_discovery::MissingStore;
use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::failing::failing;
use crate::holds::broken;
use crate::late_ending::late_ending;
use crate::scope::Scope;
use crate::stop_of::stop_of;
use crate::{Ask, World};
use cjin_nodes::ROOT;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

pub fn proven(world: &World, level: &str, zone: Option<&str>, report: &mut Report) -> Result<(), String> {
    let started = std::time::Instant::now();
    proven_on_clock(world, level, zone, report, started, &move || started.elapsed())
}

pub fn proven_on_clock(
    world: &World, level: &str, zone: Option<&str>, report: &mut Report,
    base: std::time::Instant, clock: &(dyn Fn() -> std::time::Duration + Sync),
) -> Result<(), String> {
    cjin_runner::set_limits(world.config.limits.test, world.config.limits.build);
    let missing = MissingStore::on_clock(world.store, clock);
    let bounded = BoundedRows::new(world.rows, clock, CHECK_BUDGET);
    let world = &World { store: &missing, rows: &bounded, ..*world };
    let mut result = check_receipts(world, level, zone, report, base, &bounded, &missing);
    if report.exit != 1 && result.as_ref().is_err_and(|error| stop_of(error) == Some(StopKind::Told)) {
        report.exit = late_ending(report, true);
        result = Ok(());
    }
    if let Some(met) = missing.unusable_at() {
        report.add_slower_path(cjin_report::SlowerReason::StoreUnusable, met);
    }
    if let Some(met) = bounded.fired_at() {
        report.add_slower_path(cjin_report::SlowerReason::CheckDeadline, met);
    }
    report.check_deadline = bounded.deadline();
    match (missing.unusable_reason(), result) {
        (Some(reason), Ok(())) if report.exit == 1 => {
            report.add_fault(crate::store_not_ready::store_not_ready());
            report.findings.push(crate::nothing_run::nothing_run(&reason));
            Ok(())
        }
        (_, result) if report.exit == 5 && crate::store_leaves_ending::store_leaves_ending(&missing, clock(), cjin_runner::stop_requested_at(), report) => result,
        (_, result) => crate::store_ready_fault::store_ready_fault(&missing, report).and(result),
    }
}

fn check_receipts(
    world: &World, level: &str, zone: Option<&str>, report: &mut Report, base: std::time::Instant,
    bounded: &BoundedRows<'_>, store: &MissingStore,
) -> Result<(), String> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), full: true, ..Ask::default() };
    let scope = Scope::for_receipts(world, &ask)?;
    let mut uncovered = BTreeSet::new();
    for (node, _, line) in crate::uncovered::uncovered(world, &scope, false)? {
        uncovered.insert(node);
        report.findings.push(line);
    }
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
    let unlistable: Vec<String> = nodes.iter()
        .flat_map(|(id, _)| failures.get(id).into_iter().flatten().map(move |(source, why)| (id, source, why)))
        .map(|(id, source, why)| crate::unlistable_finding::unlistable_finding(id, source, why)).collect();
    'walk: for (id, asked) in &nodes {
        let (code, now) = scope.code(id);
        for word in asked.iter() {
            if cjin_runner::stop_requested() { break 'walk; }
            bounded.at(id, word);
            let receipt = world.store.receipt_for(id, word, &code).map_err(|e| format!("4:{e}"))?;
            let (why, unread) = match check_one(world, &scope, id, word, receipt.as_ref(), &now, &unsettled) {
                Ok(checked) => checked,
                Err(error) if !unlistable.is_empty() && stop_of(&error) == Some(StopKind::Told) => break 'walk,
                Err(error) => {
                    crate::proven_fault::proven_fault(report, error, base + bounded.now(), cjin_runner::stop_requested_at())?;
                    continue;
                }
            };
            if store.unusable() { break 'walk; }
            for line in unread {
                if !report.findings.contains(&line) {
                    report.findings.push(line);
                }
            }
            let why = why.or_else(|| uncovered.contains(id).then(|| ": a changed file in it no runner covers".into()));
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
            let next = if uncovered.contains(id) {
                "Fix: declare a runner whose roots hold the file, or add its folder to a runner's roots in jin.toml.".to_owned()
            } else {
                format!("prove --level {word} proves it.")
            };
            let line = format!("not proven: {id} {word}{why}. {next}");
            if let Some(line) = report.real_stop(StopKind::NotProven, line) {
                report.findings.push(line);
            }
        }
    }
    let unproven = missing > 0 || !unlistable.is_empty();
    report.exit = if unproven { 1 } else { late_ending(report, cjin_runner::stop_requested()) };
    for line in unlistable {
        crate::listing_stop::listing_stop(report, line);
    }
    Ok(())
}

fn check_one(
    world: &World, scope: &Scope, id: &str, word: &str, receipt: Option<&cjin_store::Receipt>,
    now: &std::collections::BTreeMap<String, String>, unsettled: &std::collections::BTreeSet<String>,
) -> Result<(Option<String>, Vec<String>), String> {
    let Some(receipt) = receipt else {
        return Ok((Some(" has no receipt for its code".into()), Vec::new()));
    };
    if let Some(why) = broken(world, receipt)?.or_else(|| {
        let left = crate::left_by::left_by(receipt, now);
        (!left.is_empty()).then(|| format!("left out tests in {}", left.join(", ")))
    }) {
        return Ok((Some(format!(": its receipt no longer holds ({why})")), Vec::new()));
    }
    let changed = scope.changed.get(&(id.to_owned(), word.to_owned())).cloned().unwrap_or_default();
    let (failed, unread) = failing(world, scope, id, word, &changed, unsettled)?;
    let why = failed.first().map(|(test, outcome)| {
        let more = cjin_cases::and_more(&failed, 1).map_or_else(String::new, |m| format!(" {m}"));
        format!(": {test}{more} has a stored {outcome} for the code now")
    });
    Ok((why, crate::missing_record_lines::missing_record_lines(id, &failed, &unread)))
}
