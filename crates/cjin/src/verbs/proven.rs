//! Check proof without running a test or recording a result.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_cases::TestCase;
use cjin_discovery::matching_inventory;
use cjin_plan::plan;
use cjin_report::Report;
use cjin_rows::RowSource;
use cjin_store_db::open_store;

/// Exit 0 requires an undisputed matching pass for every test. Missing proof exits 1 and faults exit 4.
pub(crate) fn proven(args: &[String]) -> i32 {
    let json = args.iter().any(|a| a == "--json");
    let mut report = Report::default();
    if let Err(e) = proven_inner(args, &mut report) {
        return super::problem(report, &e, json, false);
    }
    if json {
        println!("{}", report.json());
    } else if let Some(why) = report.findings.first() {
        println!("{why}");
    } else {
        println!("proven: {} tests pass.", report.answered.len());
    }
    report.exit
}

/// A stale listing cannot supply test ids. Keep the matching sources and explain each missing one.
fn proven_inner(args: &[String], report: &mut Report) -> Result<(), String> {
    let ctx = match args.iter().find(|a| !a.starts_with("--")) {
        Some(commit) => crate::context::open_context_at(commit)?,
        None => open_context()?,
    };
    let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly)?;
    let mut tests = Vec::new();
    for runner in &ctx.config.runners {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            let Some(inv) = matching_inventory(&db, &source, &|r| ctx.evaluator.current(r))? else {
                report
                    .findings
                    .push(format!("not proven: the tests of {source} changed since they were listed."));
                continue;
            };
            tests.extend(inv.tests.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    report.inventory = tests.len();
    let planned = plan(&|row| ctx.evaluator.current(row), &db, tests)?;
    report.findings.extend(planned.upgrade_notice());
    report.answered = planned.answered;
    report.pending = planned.to_run;
    report.pending.extend(planned.held);
    report.remaining = report.pending.len();
    for (case, why) in &report.pending {
        report.findings.push(format!(
            "not proven: {} must run ({}); {} tests in all.",
            case.id,
            why.join(", "),
            report.remaining
        ));
    }
    for (case, answer) in &report.answered {
        if answer.outcome != "pass" {
            report.findings.push(format!(
                "not proven: {} is {} (result {}).",
                case.id, answer.outcome, answer.result_id
            ));
        }
    }
    report.exit = i32::from(!report.findings.is_empty());
    Ok(())
}
