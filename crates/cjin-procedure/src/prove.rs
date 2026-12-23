use cjin_discovery::MissingStore;
use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::cases::Listed;
use crate::wide_reason::TING;
use crate::failing::failing;
use crate::spare::spare_unlisted;
use crate::holds::broken;
use crate::known::Known;
use crate::level::Step;
use crate::scope::Scope;
use crate::select::{select, Selection};
use crate::{Ask, Proved, World};
use cjin_nodes::ROOT;
use cjin_report::Report;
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
    pub prepared: BTreeMap<(String, String), crate::stored::Stored>,
    pub product: BTreeSet<String>,
    pub named: BTreeSet<String>,
    pub proved: Proved,
    pub wants: BTreeMap<(String, String), BTreeSet<String>>,
    pub failed: BTreeSet<String>,
    pub skipped_listings: BTreeSet<String>,
    pub unlistable_nodes: BTreeMap<String, Vec<(String, String)>>,
    pub blocked_nodes: BTreeMap<String, String>,
    pub holds_reported: bool,
    pub uncovered: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub unsettled: BTreeSet<String>,
    pub spared: BTreeMap<(String, String), Vec<(cjin_cases::TestCase, cjin_report::Answer)>>,
}

pub fn prove(world: &World, ask: &Ask, report: &mut Report) -> Result<Proved, String> {
    let started = Instant::now();
    prove_on_clock(world, ask, report, &move || started.elapsed())
}

pub fn prove_on_clock(
    world: &World, ask: &Ask, report: &mut Report, clock: &(dyn Fn() -> Duration + Sync),
) -> Result<Proved, String> {
    prove_within(world, ask, report, &BoundedRows::new(world.rows, clock, CHECK_BUDGET))
}

pub fn prove_within(world: &World, ask: &Ask, report: &mut Report, bound: &BoundedRows) -> Result<Proved, String> {
    cjin_runner::set_limits(world.config.limits.test, world.config.limits.build);
    let now = || bound.now();
    let missing = MissingStore::on_clock(world.store, &now);
    let node = ask.zone.as_ref().map_or_else(|| ROOT.to_string(), |z| format!("zone:{z}"));
    bound.at(&node, &ask.level);
    let outer_ready = world.ready;
    let ready = |need| {
        bound.disarm();
        outer_ready(need)
    };
    let world = &World { store: &missing, rows: bound, ready: &ready, ..*world };
    let ended = std::cell::Cell::new(false);
    let unlistable = std::cell::Cell::new(false);
    let mut names = BTreeSet::new();
    let fallback = |reason: String, store: bool, ting: Option<String>, report: &mut Report, names: &mut BTreeSet<String>| {
        if !store {
            report.add_slower_path(cjin_report::SlowerReason::TingNotReady, bound.now());
        }
        if crate::stop_ending::stop_ending(&reason, report) {
            ended.set(true);
            Ok(Proved::default())
        } else {
            attempt(world, &missing, bound, ask, &unlistable, Some(reason), store, ting, report, names)
        }
    };
    let mut result = match world.ting.ready() {
        Err(reason) => fallback(reason.to_string(), false, None, report, &mut names),
        Ok(()) => match attempt(world, &missing, bound, ask, &unlistable, None, false, None, report, &mut names) {
            Err(error) if error.starts_with(TING) => {
                let mut met = std::mem::take(report);
                met.findings.retain(|line| !crate::ting_finding::ting_finding(line));
                let result = fallback(error[TING.len()..].to_string(), false, None, report, &mut names);
                crate::merge_attempt::merge_attempt(met, None, result.is_ok(), unlistable.get(), report);
                result
            }
            result => result,
        },
    };
    if let Some(reason) = missing.unusable_reason() {
        if !ended.get() && !matches!(&result, Err(error) if crate::stopped::stopped(error)) {
            let met = std::mem::take(report);
            let error = result.err();
            result = fallback(reason, true, met.wide.clone(), report, &mut names);
            crate::merge_attempt::merge_attempt(met, error.clone(), result.is_ok(), unlistable.get(), report);
            crate::keep_build::keep_build(error, &mut result, report);
        }
    }
    crate::finish_left_out::finish_left_out(report, names);
    if let Some(met) = missing.unusable_at() {
        report.add_slower_path(cjin_report::SlowerReason::StoreUnusable, met);
    }
    if let Some(met) = bound.fired_at() {
        report.add_slower_path(cjin_report::SlowerReason::CheckDeadline, met);
    }
    report.check_deadline = bound.deadline();
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    result
}

fn attempt(
    world: &World, missing: &MissingStore, bound: &BoundedRows, ask: &Ask,
    unlistable: &std::cell::Cell<bool>, wide: Option<String>, store: bool, ting: Option<String>, report: &mut Report,
    left_out_names: &mut BTreeSet<String>,
) -> Result<Proved, String> {
    let scope = Scope::open(world, ask, wide, store, ting, &mut report.findings)?;
    report.wide = scope.wide.clone();
    report.wide_store = scope.wide_store;
    report.wide_ting = scope.wide_ting.clone();
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = if scope.changed.is_empty() { BTreeSet::new() } else { crate::failing::unsettled(world, &scope)? };
    if !ask.include_ignored {
        unsettled.retain(|test| !ignored.contains(test));
    }
    let mut run = Run {
        left_out_names,
        bound,
        ignored,
        missing,
        world, ask, scope, decided: BTreeMap::new(), order: Vec::new(), listed: BTreeMap::new(), unlisted: Vec::new(), prepared: BTreeMap::new(), product: BTreeSet::new(),
        proved: Proved::default(), wants: BTreeMap::new(), failed: BTreeSet::new(), uncovered: BTreeSet::new(), unsettled,
        named: BTreeSet::new(), unlistable_nodes: BTreeMap::new(), blocked_nodes: BTreeMap::new(), holds_reported: false,
        no_receipt: BTreeSet::new(),
        spared: BTreeMap::new(), skipped_listings: BTreeSet::new(),
    };
    let walked = run.walk(report).and(run.report_holds(report, false));
    if !run.unlistable_nodes.is_empty() {
        unlistable.set(true);
        report.total_unknown = true;
    }
    run.left_out_names.extend(report.left_out.iter().map(|(_, path)| path.clone()));
    if let Err(error) = walked {
        if !cjin_runner::ended_by_stop(&error) {
            return Err(error);
        }
        report.findings.push(error.strip_prefix(TING).unwrap_or(&error).to_owned());
        report.total_unknown = true;
    }
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    report.total_unknown = report.total_unknown || !run.failed.is_empty() || !run.unlisted.is_empty();
    report.exit = cjin_report::finish::exit_code(report);
    if !run.unlistable_nodes.is_empty() {
        report.exit = 1;
    }
    if report.refusal.is_some() && report.faults.is_empty() {
        report.add_fault(cjin_cases::ToolFault::internal());
    }
    Ok(run.proved)
}

impl Run<'_> {
    fn nodes(&self) -> Vec<(String, Vec<String>)> {
        let mut nodes: Vec<(String, Vec<String>)> = self.scope.zones.iter().map(|z| (z.clone(), self.scope.zone_levels.clone())).collect();
        if self.scope.root {
            nodes.push((ROOT.to_string(), self.scope.repo_levels.clone()));
        }
        nodes
    }

    fn check_placement(&self) -> Result<(), String> {
        if self.scope.wide.is_some() {
            return Ok(());
        }
        for runner in &self.world.config.runners {
            if let Some(error) = self.world.runners.runner(&runner.kind).ting_not_ready() {
                return Err(crate::ting_error::ting_error(error));
            }
        }
        Ok(())
    }

    fn walk(&mut self, report: &mut Report) -> Result<(), String> {
        let nodes = self.nodes();
        let mut reaches = BTreeMap::new();
        if self.scope.wide.is_none() && !self.scope.zones.is_empty() {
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
        self.uncovered = crate::refuse_uncovered::refuse_uncovered(self.world, &self.scope, report)?;
        if self.ask.plan {
            self.report_holds(report, false)?;
            report_ignored(self, report)?;
            self.report_plan(report)?;
            return self.check_placement();
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        self.list(&borrowed, report)?;
        self.report_unlistable(&nodes, report)?;
        report_ignored(self, report)?;
        self.check_placement()?;
        if !self.ask.include_ignored {
            for (id, level, picked) in &picks {
                let key = (id.clone(), level.clone());
                let changed = self.scope.changed.get(&key).map(|c| c.files.as_slice()).unwrap_or_default();
                self.forget_reached(picked, &reaches[&key], changed, id, level)?;
            }
        }
        if !self.scope.wide_store && self.missing.unusable() {
            return Ok(());
        }
        self.run_nodes(&nodes, report)
    }

    fn pick_unheld(picked: &mut Selection, unheld: Vec<String>, receipt: &str) {
        for file in unheld {
            Selection::add(&mut picked.files, &file, format!("new or changed test file under partial receipt {receipt}"));
        }
    }

    fn decide(&self, id: &str, level: &str, report: &mut Report) -> Result<Decision, String> {
        let world = self.world;
        let (code, now) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let unrun = if self.ask.include_ignored { self.unrun_ignored(id, level)? } else { Vec::new() };
        let failing = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        let stored_receipt = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))?;
        let mut unheld = Vec::new();
        if let Some(receipt) = &stored_receipt {
            if !receipt.complete {
                unheld = crate::unheld_files::unheld_files(&self.scope, id, level);
            }
            let left = crate::left_by::left_by(receipt, &now);
            match broken(world, &receipt)? {
                None if !unrun.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} does not answer for {} ignored tests without a stored pass; they are picked.",
                        &receipt.id()[..12], unrun.len()
                    ));
                }
                None if !failing.is_empty() => {
                    let (test, outcome) = &failing[0];
                    let more = cjin_cases::and_more(&failing, 1).map_or_else(String::new, |m| format!(" {m}"));
                    report.findings.push(format!("{id} {level}: receipt {} is not trusted: {test}{more} has a stored {outcome} for the code now.", &receipt.id()[..12]));
                }
                None if !left.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} left out tests whose inputs its folder did not hold ({}); they are picked again.",
                        &receipt.id()[..12], left.join(", ")
                    ));
                }
                None if (self.ask.full || self.scope.wide.is_some()) && !receipt.complete => {
                    let run = if self.ask.full { "a full run" } else { "a full set" };
                    report.findings.push(format!("{id} {level}: receipt {} stands only for the tests it holds; {run} does not trust it.", &receipt.id()[..12]));
                }
                None if !unheld.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} stands only for the tests it holds; new or changed files are picked ({}). Tests it holds answer from stored results.",
                        &receipt.id()[..12], unheld.join(", ")
                    ));
                }
                None => {
                    return Ok(Decision::Holds {
                        receipt: receipt.id(), tests: receipt.tests.len(), complete: receipt.complete,
                    });
                }
                Some(why) => report.findings.push(format!("{id} {level}: receipt {} no longer holds: {why}.", &receipt.id()[..12])),
            }
        }
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let settings = crate::settings_moved::settings_moved(world, id, level, stored_receipt.as_ref())?;
        let mut picked = select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        if let Some(receipt) = &stored_receipt {
            Self::pick_unheld(&mut picked, unheld, &receipt.id()[..12]);
        }
        if settings && picked.all.is_none() {
            picked.all = Some(crate::settings_moved::SETTINGS_MOVED.to_string());
        }
        for test in unrun {
            Selection::add(&mut picked.ids, &test, "ignored, with no stored pass (--include-ignored)".into());
        }
        for (test, failure) in failing {
            Selection::add(&mut picked.ids, &test, format!("{}{failure} for the code now", crate::failing::STORED));
            picked.failure_holds.insert(test.clone(), failure.holds);
            report.last_results.insert(test, failure.outcome);
        }
        crate::absent_picks::absent_picks(world, &self.scope, &mut picked)?;
        Ok(Decision::Picked(picked))
    }

    pub(crate) fn unlistable(&self) -> Result<BTreeMap<(String, String), String>, String> {
        let mut out = BTreeMap::new();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let roots: BTreeSet<String> = self.needed(id, picked)?.into_iter().map(|(runner, _, target)| format!("{runner}:{target}")).collect();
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

    pub(crate) fn plan(&self, report: &mut Report, unlistable: &BTreeMap<(String, String), String>, known: &BTreeMap<String, Known>) {
        let mut named = BTreeSet::new();
        let reached = |file: &String| self.scope.guessed.contains(file) || self.scope.reach.values().any(|r| r.tests.contains_key(file));
        let touched: BTreeSet<String> = self.scope.touched_undeclared().into_iter().filter(reached)
            .filter(|f| !known.contains_key(f) && !self.undeclared(f, known)).collect();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            if let Some(why) = unlistable.get(&(id.clone(), level.clone())) {
                report.planned.push(format!("{id} {level}: {why}"));
                continue;
            }
            let before = report.planned.len();
            if let Some(all) = &picked.all {
                report.planned.push(format!("{id} {level}: every test ({all})"));
                if self.scope.wide.is_some() {
                    continue;
                }
            }
            let declared = |file: &&String| self.scope.declared.contains_key(*file);
            for (file, why) in picked.files.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", cjin_cases::shown_reasons(why).join(", ")));
            }
            let mut unknown = Vec::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !declared(file)) {
                match known.get(file) {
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
            for (file, why) in picked.uncertain.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} no earlier run saw read the change ({})", cjin_cases::shown_reasons(why).join(", ")));
            }
            for (test, why) in &picked.ids {
                report.planned.push(format!("{id} {level}: {test}, if it is a test of this level ({})", cjin_cases::shown_reasons(why).join(", ")));
            }
            if report.planned.len() == before {
                let mine: Vec<&str> = touched.iter().filter(|file| match self.scope.zone_of(file) {
                    Some(zone) => zone == *id,
                    None => id == ROOT,
                }).map(String::as_str).collect();
                if mine.is_empty() {
                    report.planned.push(format!("{id} {level}: no test; the change reaches none at this level."));
                } else {
                    report.planned.push(not_yet_known(id, level, &mine));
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
        -> Result<Result<Option<String>, String>, String> {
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

fn report_ignored(run: &Run, report: &mut Report) -> Result<(), String> {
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
