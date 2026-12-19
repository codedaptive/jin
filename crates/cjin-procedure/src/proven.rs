use cjin_discovery::MissingStore;
use crate::failing::failing;
use crate::holds::broken;
use crate::scope::Scope;
use crate::unknown_root::unknown_root;
use crate::{Ask, World};
use cjin_nodes::ROOT;
use cjin_report::Report;

pub fn proven(world: &World, level: &str, zone: Option<&str>, report: &mut Report) -> Result<(), String> {
    let missing = MissingStore::new(world.store);
    let world = &World { store: &missing, ..*world };
    let result = check_receipts(world, level, zone, report);
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    result
}

fn check_receipts(world: &World, level: &str, zone: Option<&str>, report: &mut Report) -> Result<(), String> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), full: true, ..Ask::default() };
    let mut findings = Vec::new();
    let scope = Scope::open(world, &ask, &mut findings)?;
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = crate::failing::unsettled(world, &scope)?;
    unsettled.retain(|test| !ignored.contains(test));
    let mut nodes: Vec<(String, &Vec<String>)> = scope.zones.iter().map(|z| (z.clone(), &scope.zone_levels)).collect();
    if scope.root {
        nodes.push((ROOT.to_string(), &scope.repo_levels));
    }
    let mut missing = 0;
    for (id, asked) in &nodes {
        let failed = report_roots(world, &scope, id, report)?;
        let (code, now) = scope.code(id);
        for word in asked.iter() {
            if let Some(source) = &failed {
                missing += 1;
                report.findings.push(format!("not proven: {id} {word}: its tests cannot be known (the listing of {source} failed). prove --level {word} proves it."));
                continue;
            }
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
                    let more = if failed.len() > 1 { format!(" and {} more", failed.len() - 1) } else { String::new() };
                    why = Some(format!(": {test}{more} has a stored {outcome} for the code now"));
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
    report.exit = i32::from(missing > 0);
    Ok(())
}

fn report_roots(world: &World, scope: &Scope, id: &str, report: &mut Report) -> Result<Option<String>, String> {
    let mut failed = None;
    for runner in &world.config.runners {
        for root in runner.roots.iter().filter(|root| scope.overlaps(id, &root.path)) {
            let source = format!("{}:{}", runner.name, root.path);
            if let Some((line, kept_failure)) = unknown_root(world, id, &source)? {
                report.findings.push(line);
                if kept_failure {
                    failed.get_or_insert(source);
                }
            }
        }
    }
    Ok(failed)
}
