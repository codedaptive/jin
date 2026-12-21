use cjin_discovery::MissingStore;
use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::cases::Listed;
use crate::wide_reason::TING;
use crate::failing::failing;
use crate::spare::spare_unlisted;
use crate::holds::broken;
use crate::known::Known;
use crate::level::Step;
use crate::store_ready::store_ready;
use crate::scope::Scope;
use crate::select::{select, Selection};
use crate::{Ask, Proved, World};
use cjin_nodes::ROOT;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub(crate) enum Decision {
    Holds(String),
    Picked(Selection),
}

pub(crate) struct Run<'a> {
    pub told: BTreeSet<String>,
    pub bound: &'a BoundedRows<'a>,
    pub missing: &'a MissingStore<'a>,
    pub world: &'a World<'a>,
    pub ask: &'a Ask,
    pub scope: Scope,
    pub left: BTreeMap<(String, String), BTreeSet<String>>,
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
    pub uncovered: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub unsettled: BTreeSet<String>,
    pub spared: BTreeMap<(String, String), Vec<(cjin_cases::TestCase, cjin_report::Answer)>>,
    pub owed: Vec<(cjin_cases::TestCase, String)>,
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
    let missing = MissingStore::new(world.store);
    let node = ask.zone.as_ref().map_or_else(|| ROOT.to_string(), |z| format!("zone:{z}"));
    bound.at(&node, &ask.level);
    let outer_ready = world.ready;
    let ready = |need| {
        bound.disarm();
        (!missing.unusable() || ask.full && !ask.because.is_empty()) && outer_ready(need)
    };
    let world = &World { store: &missing, rows: bound, ready: &ready, ..*world };
    let until = crate::ting_until::ting_until(Instant::now(), bound.elapsed(), cjin_runner::deadline());
    let ting = world.ting.await_ready(until);
    let result = crate::with_store::with_store(world, &missing, ask, bound, report, |report, launched| {
        let first = match &ting {
            Err(reason) => Err(format!("{TING}{reason}")),
            Ok(()) => attempt(world, &missing, bound, ask, false, report, launched),
        };
        crate::ting_result::ting_result(first, world, &missing, bound, ask, report, launched)
    });
    report.check_deadline = bound.deadline();
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    report.remaining = report.pending.len();
    result
}

fn report_unzoned(scope: &Scope, report: &mut Report) {
    if scope.unzoned.is_empty() {
        return;
    }
    for line in scope.unzoned.values() {
        if !report.findings.contains(line) {
            report.findings.push(line.clone());
        }
    }
    let files = scope.unzoned.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
    report.add_fault(cjin_cases::ToolFault::new(
        "left-out", format!("{files} added to a zone in jin.toml, or declared a level above the zones"),
    ));
}

pub(crate) fn attempt(
    world: &World, missing: &MissingStore, bound: &BoundedRows, ask: &Ask,
    no_ting: bool, report: &mut Report, launched: &mut usize,
) -> Result<Proved, String> {
    let scope = Scope::open(world, missing, ask, no_ting, &mut report.findings)?;
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = if scope.changed.is_empty() { BTreeSet::new() } else { crate::failing::unsettled(world, &scope)? };
    if !ask.include_ignored {
        unsettled.retain(|test| !ignored.contains(test));
    }
    let mut run = Run {
        told: BTreeSet::new(),
        bound,
        ignored,
        missing,
        world, ask, scope, decided: BTreeMap::new(), order: Vec::new(), listed: BTreeMap::new(), unlisted: Vec::new(), prepared: BTreeMap::new(), product: BTreeSet::new(),
        proved: Proved::default(), wants: BTreeMap::new(), failed: BTreeSet::new(), uncovered: BTreeSet::new(), unsettled,
        named: BTreeSet::new(),
        spared: BTreeMap::new(), owed: Vec::new(), left: BTreeMap::new(),
    };
    let walked = run.walk(report);
    *launched = run.proved.launched;
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    if let Err(error) = walked {
        if !cjin_runner::ended_by_stop(&error) || cjin_cases::ToolFault::from_text(&error).is_some() {
            report.total_unknown = true;
            return Err(error);
        }
        report.findings.push(error.strip_prefix(TING).unwrap_or(&error).to_owned());
        report.total_unknown = true;
        report.stopped = true;
    }
    let missing: BTreeSet<_> = run.left.values().flatten().chain(report.left_out.iter().map(|(_, path)| path))
        .map(String::as_str).collect();
    if !missing.is_empty() {
        let names = missing.into_iter().collect::<Vec<_>>().join(", ");
        report.add_fault(cjin_cases::ToolFault::new("left-out", format!("prove in a folder that holds it: {names}")));
    }
    report_unzoned(&run.scope, report);
    if !report.stopped {
        let present = |file: &str| match crate::file_present::file_present(&run.scope.states, world.rows, file) {
            Some(present) => present,
            None => run.scope.states.file(file) != cjin_rows::ABSENT,
        };
        let ids = crate::unaccounted::unaccounted(&run.owed, report, &present);
        if !ids.is_empty() {
            report.findings.push(format!(
                "{} picked tests ended neither run nor answered: {}; that is never a pass.",
                ids.len(), ids.join(", "),
            ));
            report.add_fault(cjin_cases::ToolFault::internal());
        }
    }
    report.total_unknown = report.total_unknown || !run.failed.is_empty() || !run.unlisted.is_empty();
    report.exit = cjin_report::finish::exit_code(report);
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

    pub(crate) fn check_placement(&self) -> Result<(), String> {
        if self.scope.no_ting {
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
        if !self.scope.no_ting && !self.scope.zones.is_empty() {
            report.findings.push("Ting cannot yet tell whether the change reaches a zone's public interface.".into());
        }
        for (id, levels) in &nodes {
            for level in levels {
                self.bound.at(id, level);
                let mut decision = self.decide(id, level, report)?;
                if let Decision::Picked(picked) = &mut decision {
                    let omitted = crate::left_out_picks::left_out_picks(self.world, &self.scope, id, level, picked)?;
                    self.left.entry((id.clone(), level.clone())).or_default().extend(omitted.iter().map(|(_, path)| path.clone()));
                    report.left_out.extend(omitted);
                    let left = self.left.entry((id.clone(), level.clone())).or_default();
                    crate::left_out_roots::left_out_roots(&self.scope, &self.world.config.runners, id, level, picked, left, &mut report.findings);
                    let changed = self.scope.changed.get(&(id.clone(), level.clone())).map(|c| c.files.clone()).unwrap_or_default();
                    let left = if self.scope.full { Vec::new() } else {
                        spare_unlisted(self.world, &self.scope, id, picked, &self.unsettled, self.ask.include_ignored, &changed, &mut report.findings)?
                    };
                    self.spared.insert((id.clone(), level.clone()), left);
                }
                self.decided.insert((id.clone(), level.clone()), decision);
                self.order.push((id.clone(), level.clone()));
            }
        }
        store_ready(self.missing, self.ask)?;
        if !self.scope.no_ting && self.decided.iter().any(|((id, _), decision)| {
            id == ROOT && matches!(decision, Decision::Picked(_))
        }) {
            for zone in self.scope.tree.children(ROOT) {
                self.scope.zone_reach(self.world, &zone.id)?;
            }
        }
        self.uncovered = crate::refuse_uncovered::refuse_uncovered(self.world, &self.scope, report)?;
        if self.ask.plan {
            report_ignored(self, report)?;
            self.report_plan(report)?;
            return self.check_placement();
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        self.list_or_ting(&borrowed, report)?;
        report_ignored(self, report)?;
        self.check_placement()?;
        store_ready(self.missing, self.ask)?;
        self.run_nodes(&nodes, report)
    }

    fn decide(&self, id: &str, level: &str, report: &mut Report) -> Result<Decision, String> {
        let world = self.world;
        let (code, now) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let unrun = if self.ask.include_ignored { self.unrun_ignored(id, level)? } else { Vec::new() };
        let failing = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        let unstored = if let Some(receipt) = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))? {
            let left = crate::left_by::left_by(&receipt, &now);
            match broken(world, self.missing, &receipt)? {
                None if !unrun.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} does not answer for {} ignored tests without a stored pass; they are picked.",
                        &receipt.id()[..12], unrun.len()
                    ));
                }
                None if !failing.is_empty() => {
                    let (test, outcome) = &failing[0];
                    let more = if failing.len() > 1 { format!(" and {} more", failing.len() - 1) } else { String::new() };
                    report.findings.push(format!("{id} {level}: receipt {} is not trusted: {test}{more} has a stored {outcome} for the code now.", &receipt.id()[..12]));
                }
                None if !left.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} left out tests whose inputs its folder did not hold ({}); they are picked again.",
                        &receipt.id()[..12], left.join(", ")
                    ));
                }
                None if self.ask.full => {
                    report.findings.push(format!("{id} {level}: receipt {} does not answer a full run; every test it holds runs again.", &receipt.id()[..12]));
                }
                None => {
                    let rid = receipt.id();
                    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
                    report.receipts.push(format!("{id} {level}: receipt {} holds ({stands}, {} tests).", &rid[..12], receipt.tests.len()));
                    report.held += receipt.tests.len();
                    return Ok(Decision::Holds(rid));
                }
                Some(why) => report.findings.push(format!("{id} {level}: receipt {} no longer holds: {why}.", &receipt.id()[..12])),
            }
            crate::holds::unstored(self.missing, &receipt).unwrap_or_default()
        } else { Vec::new() };
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let mut picked = select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        for test in unstored {
            Selection::add(&mut picked.ids, &test, "the result its receipt held is no longer stored".into());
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
                if self.scope.no_ting {
                    continue;
                }
            }
            let declared = |file: &&String| self.scope.declared.contains_key(*file);
            for (file, why) in picked.files.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", cjin_report::cut_why(why).join(", ")));
            }
            let mut unknown = Vec::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !declared(file)) {
                match known.get(file) {
                    _ if self.undeclared(file, known) => {
                        report.planned.push(format!("{id} {level}: the tests in {file}, which declares no level ({})", cjin_report::cut_why(why).join(", ")));
                        if named.insert(file) {
                            report.findings.push(self.scope.level_line(self.world.top, file, &self.world.config.levels));
                        }
                    }
                    Some(Known::Product) if self.scope.owns_product(id, level, file) => {
                        report.planned.push(format!("{id} {level}: the tests inside product code in {file} ({})", cjin_report::cut_why(why).join(", ")));
                    }
                    Some(_) => {}
                    None => unknown.push(file.as_str()),
                }
            }
            if !unknown.is_empty() {
                report.planned.push(not_yet_known(id, level, &unknown));
            }
            for (file, why) in picked.uncertain.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} no earlier run saw read the change ({})", cjin_report::cut_why(why).join(", ")));
            }
            for (test, why) in &picked.ids {
                report.planned.push(format!("{id} {level}: {test}, if it is a test of this level ({})", cjin_report::cut_why(why).join(", ")));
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
    let more = if files.len() > 3 { format!(" and {} more", files.len() - 3) } else { String::new() };
    format!(
        "{id} {level}: not yet known: the change reaches {}{more}, declaring no level; a proof lists {} first and \
         runs each one the runner lists tests in at every level its place allows, named with the line to add.",
        names.join(", "), if files.len() == 1 { "it" } else { "them" }
    )
}
