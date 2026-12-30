use super::shown_id::shown_id;
use cjin_cases::{source_key, RunnerConfig};
use cjin_procedure::ListingWhy;
use cjin_store::{Store, LISTING_NOTE_KIND};

pub(super) fn shown(
    db: &(dyn Store + Sync), result: Option<&str>, runners: &[RunnerConfig],
    listing_why: &dyn Fn(&str) -> Result<Option<ListingWhy>, String>,
) -> Result<String, String> {
    match result {
        Some(id) => shown_id(id, db.observation_of(id), &|| db.output_for(id)),
        None => {
            let mut text = findings_shown(db.findings()?, runners, listing_why)?;
            for call in db.unclosed_calls()? {
                text.push_str(&format!("call with no recorded end: PID {}, started at {} ms since the Unix epoch\n", call.pid, call.started_ms));
            }
            Ok(text)
        }
    }
}

fn findings_shown(
    findings: Vec<(String, String)>, runners: &[RunnerConfig],
    listing_why: &dyn Fn(&str) -> Result<Option<ListingWhy>, String>,
) -> Result<String, String> {
    let mut text = String::new();
    let mut has_listing = false;
    for (kind, message) in findings {
        if kind == LISTING_NOTE_KIND {
            has_listing = true;
            continue;
        }
        text.push_str(&format!("{kind}: {message}\n"));
    }
    if !has_listing {
        return Ok(text);
    }
    let mut clean = String::new();
    for runner in runners {
        for root in &runner.roots {
            let source = source_key(&runner.name, &root.path);
            match listing_why(&source)? {
                Some(ListingWhy::Failed(why)) => text.push_str(&format!("{LISTING_NOTE_KIND}: the tests of {source} could not be listed: {why}\n")),
                Some(ListingWhy::Clean) => clean.push_str(&format!("{LISTING_NOTE_KIND}: the tests of {source} were listed\n")),
                None => {}
            }
        }
    }
    Ok(text + &clean)
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
