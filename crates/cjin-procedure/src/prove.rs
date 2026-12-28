use cjin_discovery::MissingStore;
use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::cases::Listed;
use crate::spare::spare_unlisted;
use crate::known::Known;
use crate::level::Step;
use crate::scope::Scope;
use crate::selection::Selection;
use crate::{Ask, Proved, World};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use cjin_store::Store;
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
}

pub fn prove(world: &World, ask: &Ask, report: &mut Report) -> (Proved, Result<(), RunFault>) {
    let started = Instant::now();
    prove_on_clock(world, ask, report, &move || started.elapsed())
}

pub fn prove_on_clock(
    world: &World, ask: &Ask, report: &mut Report, clock: &(dyn Fn() -> Duration + Sync),
) -> (Proved, Result<(), RunFault>) {
    prove_within(world, ask, report, &BoundedRows::new(world.rows, clock, CHECK_BUDGET))
}

pub fn prove_within(world: &World, ask: &Ask, report: &mut Report, bound: &BoundedRows) -> (Proved, Result<(), RunFault>) {
    let runs_from = cjin_runner::runs_ended();
    cjin_runner::set_limits(world.config.limits.test, world.config.limits.build);
    let now = || bound.now();
    let missing = MissingStore::on_clock(world.store, &now);
    let node = ask.zone.as_ref().map_or_else(|| ROOT.to_string(), |z| format!("zone:{z}"));
    bound.at(&node, &ask.level);
    let outer_ready = world.ready;
    let ready = |need| {
        bound.disarm();
        !missing.unusable() && outer_ready(need)
    };
    let world = &World { store: &missing, rows: bound, ready: &ready, ..*world };
    let mut unlistable = false;
    let mut names = BTreeSet::new();
    let (paths, read) = crate::sparse_paths::sparse_paths(world.repo, world.top, cjin_runner::deadline());
    let asked = Instant::now();
    let until = cjin_runner::ting_wait_end(Some(asked.checked_sub(bound.elapsed()).unwrap_or(asked)));
    let waited = read.map(|()| world.ting.await_ready(until, &paths.left_out));
    let (proved, result) = crate::with_store::with_store(world, &missing, ask, bound, runs_from, report, |report, proved, unlisted| {
        let mut state = crate::attempt_state::AttemptState {
            proved, runs_from, unlistable: &mut unlistable, left_out_names: &mut names, paths: &paths, until,
            listed: BTreeSet::new(), refused: BTreeSet::new(), told: None, placement_causes: Vec::new(), unlisted, call_scope: crate::call_scope::call_scope(&world.config.zones, ask, None),
        };
        let first = crate::first_attempt::first_attempt(&waited, world, &missing, bound, ask, report, &mut state);
        let ended = crate::ting_result::ting_result(first, world, &missing, bound, ask, report, &mut state);
        crate::name_told::name_told(
            state.told.take().map(|(_, told)| told), crate::runs_ended_since::runs_ended_since(state.runs_from), ended.is_ok(), report,
        );
        ended
    });
    crate::finish_left_out::finish_left_out(report, names);
    report.default_base = ask.default_base.line(&ask.base);
    report.check_deadline = bound.deadline();
    report.set_aside = missing.set_aside().map(|s| (s.old, s.new));
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    if let Some(met) = missing.unusable_at() {
        report.add_slower_path(cjin_report::SlowerReason::StoreUnusable, met);
    }
    if let Some(met) = bound.fired_at() {
        report.add_slower_path(cjin_report::SlowerReason::CheckDeadline, met);
    }
    report.remaining = report.pending.len();
    if unlistable && !matches!(result, Err(RunFault::Failed(_))) {
        report.total_unknown = true;
        report.exit = 1;
    }
    let result = crate::drain_faults_left::drain_faults_left(world, report, result, ask.plan);
    report.told = cjin_runner::stop_requested();
    (proved, result)
}

impl Run<'_> {
    fn nodes(&self) -> Vec<(String, Vec<String>)> {
        let mut nodes: Vec<(String, Vec<String>)> = self.scope.zones.iter().map(|z| (z.clone(), self.scope.zone_levels.clone())).collect();
        if self.scope.root {
            nodes.push((ROOT.to_string(), self.scope.repo_levels.clone()));
        }
        nodes
    }

    fn check_placement(&mut self, report: &mut Report) -> Result<Option<RunFault>, RunFault> {
        let mut cut = None;
        if self.scope.no_ting {
            return Ok(cut);
        }
        for runner in &self.world.config.runners {
            let Some(error) = self.world.runners.runner(&runner.kind).ting_not_ready() else { continue };
            let error = crate::ting_error::ting_error(error, self.world.top);
            match error {
                stop @ RunFault::Stopped(StopKind::Bound, _) => {
                    cut.get_or_insert(stop);
                }
                error if cut.is_some() => {
                    self.told = crate::later_placement_error::later_placement_error(&error, Instant::now(), report, &mut self.placement_causes);
                    if self.told.is_some() {
                        break;
                    }
                }
                error => return Err(error),
            }
        }
        Ok(cut)
    }

    pub(crate) fn walk(&mut self, report: &mut Report) -> Result<(), RunFault> {
        let nodes = self.nodes();
        let mut reaches = BTreeMap::new();
        if !self.scope.no_ting && !self.scope.zones.is_empty() {
            report.findings.push(ting_text!(reach).into());
        }
        for (id, levels) in &nodes {
            for level in levels {
                self.bound.at(id, level);
                let mut decision = self.decide(id, level, report)?;
                if let Decision::Picked(picked) = &mut decision {
                    let omitted = crate::left_out_picks::left_out_picks(self.world, &self.scope, id, level, picked)?;
                    if self.note_left_out_roots(id, level, picked, &mut report.findings) || !omitted.is_empty() {
                        self.no_receipt.insert((id.clone(), level.clone()));
                    }
                    report.left_out.extend(omitted);
                    let changed = self.scope.changed.get(&(id.clone(), level.clone())).map(|c| c.files.clone()).unwrap_or_default();
                    reaches.insert((id.clone(), level.clone()), picked.uncertain.keys().cloned().collect());
                    let left = spare_unlisted(self.world, &self.scope, id, picked, &self.unsettled, self.ask.include_ignored, &changed, &mut report.findings)?;
                    self.spared.insert((id.clone(), level.clone()), left);
                }
                self.decided.insert((id.clone(), level.clone()), decision);
                self.order.push((id.clone(), level.clone()));
            }
        }
        let answering: Vec<String> = self.decided.values().filter_map(|d| match d { Decision::Holds { receipt, .. } => Some(receipt.clone()), _ => None }).collect();
        if !self.ask.plan && !answering.is_empty() {
            self.world.store.hold_answered(&[], &answering, &[]).map_err(|e| format!("4:{e}"))?;
        }
        crate::store_ready::store_ready(self.missing)?;
        if !self.scope.no_ting && self.decided.iter().any(|((id, _), decision)| {
            id == ROOT && matches!(decision, Decision::Picked(_))
        }) {
            for zone in self.scope.tree.children(ROOT) {
                self.scope.zone_reach(self.world, &zone.id)?;
            }
        }
        self.uncovered = Some(crate::refuse_uncovered::refuse_uncovered(self.world, &self.scope, report)?);
        if self.ask.plan {
            self.report_holds(report, false)?;
            report_ignored(self, report)?;
            self.report_plan(report)?;
            self.check_placement(report)?;
            return Ok(());
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        let gone = match self.list(&borrowed, report) {
            Err(cut) if self.listing_cut.end.is_some() => return Err(self.cut_stop(&nodes, cut, report)),
            listed => listed?,
        };
        let rest = (|| -> Result<(), RunFault> {
            self.report_unlistable(&nodes, report)?;
            report_ignored(self, report)?;
            if let Some(stop) = self.check_placement(report)? {
                self.placement_cut(stop, &picks, report)?;
                if self.told.is_some() {
                    return Ok(());
                }
            }
            if !self.ask.include_ignored {
                for (id, level, picked) in &picks {
                    let key = (id.clone(), level.clone());
                    let changed = self.scope.changed.get(&key).map(|c| c.files.as_slice()).unwrap_or_default();
                    self.forget_reached(picked, &reaches[&key], changed, id, level)?;
                }
            }
            crate::store_ready::store_ready(self.missing)?;
            self.run_nodes(&nodes, report)?;
            self.temp_fault.as_ref().map_or(Ok(()), |(text, _)| Err(RunFault::Failed(text.clone())))
        })();
        gone.map_or(rest, |failure| Err(RunFault::Failed(failure)))
    }

    pub(crate) fn unlistable(&self) -> Result<BTreeMap<(String, String), String>, RunFault> {
        let mut out = BTreeMap::new();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let roots: BTreeSet<String> = self.needed(id, picked)?.into_iter()
                .filter(|(runner, _, target)| self.world.config.runner(runner).is_none_or(|runner| crate::failed_root::failed_root(runner, target).is_none()))
                .map(|(runner, _, target)| format!("{runner}:{target}")).collect();
            for source in roots {
                if let Some(why) = self.listing_failed(&source)? {
                    out.entry((id.clone(), level.clone())).or_insert(format!(
                        "its tests cannot be known: the last listing of {source} failed for the files it holds now ({why}). Fix \
                         what stopped it."
                    ));
                }
            }
        }
        Ok(out)
    }

    pub(crate) fn plan(
        &self, report: &mut Report, unlistable: &BTreeMap<(String, String), String>, failed: &crate::failed_roots::FailedRoots,
        known: &BTreeMap<String, Known>,
    ) {
        let none = BTreeMap::new();
        let mut named = BTreeSet::new();
        let reached = |file: &String| self.scope.guessed.contains(file) || self.scope.reach.values().any(|r| r.tests.contains_key(file));
        let touched: BTreeSet<String> = self.scope.touched_undeclared().into_iter().filter(reached)
            .filter(|f| !known.contains_key(f) && !self.undeclared(f, known)).collect();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let failed = failed.get(&(id.clone(), level.clone())).unwrap_or(&none);
            let stood_in = |pick: &str| crate::stood_in::stood_in(&self.world.config.runners, failed, pick);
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

fn report_ignored(run: &Run, report: &mut Report) -> Result<(), RunFault> {
    if run.ask.include_ignored {
        return Ok(());
    }
    let mut count = 0;
    for test in &run.ignored {
        for (id, level) in &run.order {
            if run.ignored_owner(test, id, level)?.is_some() {
                count += 1;
                break;
            }
        }
    }
    report.findings.extend(crate::ignored_line::ignored_line(count));
    Ok(())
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
