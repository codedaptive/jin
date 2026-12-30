use cjin_discovery::MissingStore;
use crate::bounded_rows::BoundedRows;
use crate::cases::Listed;
use crate::known::Known;
use crate::step::Step;
use crate::scope::Scope;
use crate::selection::Selection;
use crate::{prove_on_clock, Ask, Proved, World};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub(crate) enum Decision {
    Holds { receipt: String, tests: usize, complete: bool },
    Picked(Selection),
}

pub(crate) struct Run<'a> {
    pub(crate) bound: &'a BoundedRows<'a>,
    pub missing: &'a MissingStore<'a>,
    pub world: &'a World<'a>,
    pub settlement: &'a (dyn cjin_store::RunSettlement + Sync),
    pub watch: Option<(&'a dyn cjin_rows::WatchJudge, Duration)>,
    pub table: Option<(crate::TableWatch<'a>, &'a std::sync::OnceLock<Vec<std::path::PathBuf>>)>,
    pub work: &'a mut crate::watch_work::WatchWork,
    pub ask: &'a Ask,
    pub scope: Scope,
    pub left_out_names: &'a mut BTreeSet<String>,
    pub no_receipt: BTreeSet<(String, String)>,
    pub decided: BTreeMap<(String, String), Decision>,
    pub order: Vec<(String, String)>,
    pub listed: BTreeMap<String, Vec<Listed>>,
    pub unlisted: Vec<cjin_cases::TestCase>,
    pub prepared: BTreeMap<(String, String), crate::judged::Judged>,
    pub product: BTreeSet<String>,
    pub named: BTreeSet<String>,
    pub proved: Proved,
    pub wants: BTreeMap<(String, String), BTreeSet<String>>,
    pub failed: BTreeSet<String>,
    pub unkept_roots: BTreeSet<String>,
    pub skipped_listings: BTreeSet<String>,
    pub unkept_listings: BTreeMap<String, String>,
    pub unlistable_nodes: BTreeMap<String, Vec<(String, String)>>,
    pub blocked_nodes: BTreeMap<String, String>,
    pub holds_reported: bool,
    pub uncovered: Option<BTreeSet<String>>,
    pub known_uncovered: BTreeSet<String>,
    pub deferred: BTreeMap<String, String>,
    pub ignored: BTreeSet<String>,
    pub unsettled: BTreeSet<String>,
    pub spared: BTreeMap<(String, String), Vec<(cjin_cases::TestCase, cjin_report::Answer)>>,
    pub listing_cut: crate::listing_cut::ListingCut,
    pub temp_fault: Option<(String, Instant)>,
    pub temp_sources: BTreeSet<String>,
    pub wait_cut: Option<String>,
    pub told: Option<(StopKind, String)>,
    pub placement_causes: Vec<String>,
    pub refused_roots: BTreeSet<String>,
    pub unreadable_named: BTreeSet<String>,
    pub unreadable_holders: Vec<(String, String)>,
    pub unreadable_files: BTreeSet<String>,
    pub uncollected_files: BTreeSet<String>,
    pub picked_uncollected: BTreeSet<String>,
    pub ended_runners: BTreeSet<String>,
}

pub fn prove(
    world: &World, settlement: &(dyn cjin_store::RunSettlement + Sync), watcher: Option<crate::TableWatch>,
    ask: &Ask, report: &mut Report,
) -> (Proved, Result<(), RunFault>) {
    let started = Instant::now();
    prove_on_clock(world, settlement, watcher, ask, report, &move || started.elapsed())
}

impl Run<'_> {
    pub(crate) fn unlistable(&self) -> Result<BTreeMap<(String, String), String>, RunFault> {
        let mut out = BTreeMap::new();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let roots: BTreeSet<String> = self.needed(id, picked)?.into_iter()
                .filter(|(runner, _, target)| self.world.config.runner(runner).is_none_or(|runner| crate::failed_root::failed_root(runner, target).is_none()))
                .map(|(runner, _, target)| cjin_cases::source_key(&runner, &target)).collect();
            for source in roots {
                if let Some(why) = self.listing_failed(&source)? {
                    out.entry((id.clone(), level.clone())).or_insert(format!(
                        "its tests cannot be known: the last listing of {} failed for the files it holds now ({why}). Fix \
                         what stopped it.", cjin_cases::own_root(&self.world.config.runners, &source)
                    ));
                }
            }
        }
        Ok(out)
    }

    pub(crate) fn plan(
        &self, report: &mut Report, unlistable: &BTreeMap<(String, String), String>, failed: &crate::failed_roots::FailedRoots,
        known: &BTreeMap<String, Known>,
    ) -> Result<(), RunFault> {
        let none = BTreeMap::new();
        let mut named = BTreeSet::new();
        let reached = |file: &String| self.scope.guessed.contains(file) || self.scope.reach.values().any(|r| r.tests.contains_key(file));
        let touched: BTreeSet<String> = self.scope.touched_undeclared().into_iter().filter(reached)
            .filter(|f| !known.contains_key(f) && !self.undeclared(f, known)).collect();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let failed = failed.get(&(id.clone(), level.clone())).unwrap_or(&none);
            let stood_in = |pick: &str| crate::stood_in::stood_in(&self.world.config.runners, failed, &self.scope.answering, pick);
            report.planned.extend(failed.values().cloned());
            if let Some(why) = unlistable.get(&(id.clone(), level.clone())) {
                report.planned.push(format!("{id} {level}: {why}"));
                continue;
            }
            let before = report.planned.len();
            if let Some(all) = &picked.all {
                report.planned.push(format!("{id} {level}: every test ({all})"));
                if self.scope.no_ting {
                    continue;
                }
            }
            let declared = |file: &&String| self.scope.declared.contains_key(*file);
            for (file, why) in picked.files.iter().filter(|(file, _)| declared(file) && !stood_in(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", cjin_cases::shown_reasons(why).join(", ")));
            }
            let mut unknown = Vec::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !declared(file)) {
                match known.get(file) {
                    _ if stood_in(file) => {}
                    _ if self.undeclared(file, known) => {
                        report.planned.push(format!("{id} {level}: the tests in {file}, which declares no level ({})", cjin_cases::shown_reasons(why).join(", ")));
                        if named.insert(file) {
                            report.findings.push(self.scope.level_line(self.world.top, file, &self.world.config.levels));
                        }
                    }
                    Some(Known::Product) if self.scope.owns_product(id, level, file) => {
                        report.planned.push(format!("{id} {level}: the tests inside product code in {file} ({})", cjin_cases::shown_reasons(why).join(", ")));
                    }
                    Some(_) => {}
                    None => unknown.push(file.as_str()),
                }
            }
            if !unknown.is_empty() {
                report.planned.push(not_yet_known(id, level, &unknown));
            }
            for (file, why) in picked.uncertain.iter().filter(|(file, _)| declared(file) && !stood_in(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} no earlier run saw read the change ({})", cjin_cases::shown_reasons(why).join(", ")));
            }
            for (test, why) in picked.ids.iter().filter(|(test, _)| !stood_in(test)) {
                report.planned.push(format!("{id} {level}: {test}, if it is a test of this level ({})", cjin_cases::shown_reasons(why).join(", ")));
            }
            if report.planned.len() == before {
                let mine: Vec<&str> = touched.iter().filter(|file| match self.scope.zone_of(file) {
                    Some(zone) => zone == *id,
                    None => id == ROOT,
                }).filter(|file| !stood_in(file)).map(String::as_str).collect();
                if !mine.is_empty() {
                    report.planned.push(not_yet_known(id, level, &mine));
                } else if failed.is_empty() {
                    report.planned.push(format!("{id} {level}: no test; the change reaches none at this level."));
                }
            }
        }
        if !self.decided.is_empty() {
            report.findings.push("--plan lists nothing and builds nothing: stored results are judged when the tests are listed.".into());
        }
        Ok(())
    }

    pub(crate) fn undeclared_planned(&self) -> BTreeSet<String> {
        let mut files = self.scope.touched_undeclared();
        for decision in self.decided.values() {
            if let Decision::Picked(picked) = decision {
                files.extend(picked.files.keys().chain(picked.uncertain.keys()).filter(|f| !self.scope.declared.contains_key(*f)).cloned());
            }
        }
        files
    }

    fn undeclared(&self, file: &str, known: &BTreeMap<String, Known>) -> bool {
        match known.get(file) {
            Some(&listed) => crate::undeclared_test_file(file, &self.scope.declared, listed),
            None => !self.scope.declared.contains_key(file) && cjin_cases::is_test_module_file(file),
        }
    }

    pub(crate) fn climb(&mut self, id: &str, levels: &[String], children: Vec<String>, report: &mut Report)
        -> Result<Result<Option<String>, String>, RunFault> {
        let mut below = children;
        let mut top = None;
        for (at, level) in levels.iter().enumerate() {
            match self.level(id, level, below.clone(), report)? {
                Step::Holds(receipt) => {
                    below = vec![receipt.clone()];
                    top = Some(receipt);
                }
                Step::Blocked(why) => {
                    for above in &levels[at + 1..] {
                        report.not_run.push(format!("{id} {above}: not run; {why}."));
                    }
                    return Ok(Err(why));
                }
            }
        }
        Ok(Ok(top))
    }
}

fn not_yet_known(id: &str, level: &str, files: &[&str]) -> String {
    let names: Vec<&str> = files.iter().take(3).copied().collect();
    let more = cjin_cases::and_more(files, 3).map_or_else(String::new, |m| format!(" {m}"));
    format!(
        "{id} {level}: not yet known: the change reaches {}{more}, declaring no level; a proof lists {} first and \
         runs each one the runner lists tests in at every level its place allows, named with the line to add.",
        names.join(", "), if files.len() == 1 { "it" } else { "them" }
    )
}
