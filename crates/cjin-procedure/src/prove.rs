use cjin_discovery::MissingStore;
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

#[derive(Clone)]
pub(crate) enum Decision {
    Holds(String),
    Picked(Selection),
}

pub(crate) struct Run<'a> {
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
    pub bounded: BTreeSet<String>,
    pub uncovered: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub unsettled: BTreeSet<String>,
    pub stored_failures: BTreeMap<String, cjin_report::Answer>,
    pub spared: BTreeMap<(String, String), Vec<(cjin_cases::TestCase, cjin_report::Answer)>>,
}

pub fn prove(world: &World, ask: &Ask, report: &mut Report) -> Result<Proved, String> {
    let missing = MissingStore::new(world.store);
    let world = &World { store: &missing, ..*world };
    let fallback = |reason: String, launched, restart: bool, report: &mut Report| {
        if let Some(result) = crate::stop_ending::stop_ending(&reason, report, launched) {
            return result;
        }
        let met = std::mem::take(report);
        let wide = if restart { world.runners.wide() } else { None };
        let retry = World { runners: wide.unwrap_or(world.runners), ..*world };
        let result = attempt(&retry, &missing, ask, Some(reason), report).map_err(|(error, _)| error);
        if let Some(runners) = wide {
            runners.finish();
            report.findings.extend(runners.notes());
        }
        let stopped = report.exit == 1;
        crate::restart::keep_met(met, report);
        if stopped {
            report.exit = 1;
        }
        result
    };
    let result = match world.ting.ready() {
        Err(reason) => fallback(reason.to_string(), 0, false, report),
        Ok(()) => match attempt(world, &missing, ask, None, report) {
            Err((error, launched)) if error.starts_with(TING) => fallback(error[TING.len()..].to_string(), launched, true, report),
            result => result.map_err(|(error, _)| error),
        },
    };
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    result
}

fn attempt(world: &World, missing: &MissingStore, ask: &Ask, wide: Option<String>, report: &mut Report) -> Result<Proved, (String, usize)> {
    let mut run = None;
    let walked = open(world, missing, ask, wide, report).and_then(|r| run.insert(r).walk(report));
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    report.total_unknown |= walked.as_ref().is_err_and(|error| !error.starts_with(TING))
        || run.as_ref().is_some_and(|r| !r.failed.is_empty() || !r.bounded.is_empty() || !r.unlisted.is_empty());
    let mut proved = run.map(|r| r.proved).unwrap_or_default();
    let stopped = crate::stop_finding::stop_finding(walked, report);
    if report.exit != 1 {
        report.exit = cjin_report::finish::exit_code(report);
    }
    proved.stopped += stopped.map_err(|error| (error, proved.launched))?;
    Ok(proved)
}

fn open<'a>(
    world: &'a World<'a>, missing: &'a MissingStore<'a>, ask: &'a Ask, wide: Option<String>, report: &mut Report,
) -> Result<Run<'a>, String> {
    let scope = Scope::open(world, ask, wide, &mut report.findings)?;
    report.wide = scope.wide.clone();
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = if scope.changed.is_empty() { BTreeSet::new() } else { crate::failing::unsettled(world, &scope)? };
    if !ask.include_ignored {
        unsettled.retain(|test| !ignored.contains(test));
    }
    Ok(Run {
        ignored,
        missing,
        world, ask, scope, decided: BTreeMap::new(), order: Vec::new(), listed: BTreeMap::new(), unlisted: Vec::new(), prepared: BTreeMap::new(), product: BTreeSet::new(),
        proved: Proved::default(), wants: BTreeMap::new(), failed: BTreeSet::new(), uncovered: BTreeSet::new(), unsettled,
        named: BTreeSet::new(), stored_failures: BTreeMap::new(), bounded: BTreeSet::new(),
        spared: BTreeMap::new(), left: BTreeMap::new(),
    })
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
        if self.ask.include_ignored && self.ask.zone.is_some() && !self.ask.plan {
            let inventory = Selection { all: Some("list ignored tests in the named zone".into()), ..Selection::default() };
            let requests: Vec<_> = self.scope.changed.keys().map(|(id, level)| (id.clone(), level.clone(), &inventory)).collect();
            self.list(&requests, report)?;
        }
        let mut reaches = BTreeMap::new();
        if self.scope.wide.is_none() && !self.scope.zones.is_empty() {
            report.findings.push("Ting cannot yet tell whether the change reaches a zone's public interface.".into());
        }
        for (id, levels) in &nodes {
            for level in levels {
                let mut decision = self.decide(id, level, report)?;
                if let Decision::Picked(picked) = &mut decision {
                    let omitted = crate::left_out_picks::left_out_picks(self.world, &self.scope, id, level, picked)?;
                    self.left.entry((id.clone(), level.clone())).or_default().extend(omitted.iter().map(|(_, path)| path.clone()));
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
            report_ignored(self, report)?;
            self.report_plan(report)?;
            return self.check_placement();
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        self.list(&borrowed, report)?;
        report_ignored(self, report)?;
        self.check_placement()?;
        if !self.ask.include_ignored {
            for (id, level, picked) in &picks {
                let key = (id.clone(), level.clone());
                let changed = self.scope.changed.get(&key).map(|c| c.files.as_slice()).unwrap_or_default();
                self.forget_reached(picked, &reaches[&key], changed, id, level)?;
            }
        }
        self.run_nodes(&nodes, report)
    }

    fn decide(&mut self, id: &str, level: &str, report: &mut Report) -> Result<Decision, String> {
        let world = self.world;
        let (code, now) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let unrun = if self.ask.include_ignored { self.unrun_ignored(id, level)? } else { Vec::new() };
        let failing = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        if let Some(receipt) = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))? {
            let left = crate::left_by::left_by(&receipt, &now);
            match broken(world, &receipt)? {
                None if !unrun.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} does not answer for {} ignored tests without a stored pass; they are picked.",
                        &receipt.id()[..12], unrun.len()
                    ));
                }
                None if !failing.is_empty() => {
                    let (test, answer) = &failing[0];
                    let more = if failing.len() > 1 { format!(" and {} more", failing.len() - 1) } else { String::new() };
                    report.findings.push(format!("{id} {level}: receipt {} is not trusted: {test}{more} has a stored {} for the code now.", &receipt.id()[..12], answer.outcome));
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
                None => {
                    let rid = receipt.id();
                    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
                    report.receipts.push(format!("{id} {level}: receipt {} holds ({stands}, {} tests).", &rid[..12], receipt.tests.len()));
                    report.held += receipt.tests.len();
                    return Ok(Decision::Holds(rid));
                }
                Some(why) => report.findings.push(format!("{id} {level}: receipt {} no longer holds: {why}.", &receipt.id()[..12])),
            }
        }
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let mut picked = select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        for test in unrun {
            Selection::add(&mut picked.ids, &test, "ignored, with no stored pass (--include-ignored)".into());
        }
        for (test, answer) in failing {
            Selection::add(&mut picked.ids, &test, format!("{}{} for the code now", crate::failing::STORED, answer.outcome));
            self.stored_failures.insert(test, answer);
        }
        Ok(Decision::Picked(picked))
    }

    pub(crate) fn unlistable(&self, report: &mut Report)
        -> Result<(BTreeMap<(String, String), String>, BTreeSet<String>), String> {
        let mut out = BTreeMap::new();
        let mut available = BTreeSet::new();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let (roots, faulted) = self.needed(id, picked)?;
            for (source, message) in faulted {
                crate::cases::listing_fault(report, &source, &message);
                out.entry((id.clone(), level.clone())).or_insert_with(|| {
                    format!("its tests cannot be known: a tool fault prevented checking the listing of {source}.")
                });
            }
            let sources: BTreeSet<String> = roots.into_iter().map(|(runner, target)| format!("{runner}:{target}")).collect();
            for source in &sources {
                if let Some(why) = self.listing_failed(source)? {
                    out.entry((id.clone(), level.clone())).or_insert(format!(
                        "its tests cannot be known: the last listing of {source} failed for the files it holds now ({why}). Fix \
                         what stopped it."
                    ));
                }
            }
            if !out.contains_key(&(id.clone(), level.clone())) {
                available.extend(sources);
            }
        }
        Ok((out, available))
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
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", why.join(", ")));
            }
            let mut unknown = Vec::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !declared(file)) {
                match known.get(file) {
                    _ if self.undeclared(file, known) => {
                        report.planned.push(format!("{id} {level}: the tests in {file}, which declares no level ({})", why.join(", ")));
                        if named.insert(file) {
                            report.findings.push(self.scope.level_line(self.world.top, file, &self.world.config.levels));
                        }
                    }
                    Some(Known::Product) if self.scope.owns_product(id, level, file) => {
                        report.planned.push(format!("{id} {level}: the tests inside product code in {file} ({})", why.join(", ")));
                    }
                    Some(_) => {}
                    None => unknown.push(file.as_str()),
                }
            }
            if !unknown.is_empty() {
                report.planned.push(not_yet_known(id, level, &unknown));
            }
            for (file, why) in picked.uncertain.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} no earlier run saw read the change ({})", why.join(", ")));
            }
            for (test, why) in &picked.ids {
                report.planned.push(format!("{id} {level}: {test}, if it is a test of this level ({})", why.join(", ")));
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
