//! The one procedure.
use crate::cases::Listed;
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

/// How a node at a level stands before anything runs: its receipt holds (by its id), or these tests are picked.
#[derive(Clone)]
pub(crate) enum Decision {
    Holds(String),
    Picked(Selection),
}

/// One proof under way: what it works over and asks for, its scope, each node and level's decision, what each runner
/// root listed, the tests of each node and level judged before anything runs, the product files already reported,
/// and what it leaves its caller.
pub(crate) struct Run<'a> {
    pub world: &'a World<'a>,
    pub ask: &'a Ask,
    pub scope: Scope,
    pub decided: BTreeMap<(String, String), Decision>,
    /// The nodes and levels in the order they were decided: zones by id, then the repository; levels lowest first.
    pub order: Vec<(String, String)>,
    pub listed: BTreeMap<String, Vec<Listed>>,
    /// The tests a refused listing left without a result.
    pub unlisted: Vec<cjin_cases::TestCase>,
    /// Each picked node and level's tests judged against their stored results, before anything runs.
    pub prepared: BTreeMap<(String, String), crate::stored::Stored>,
    pub product: BTreeSet<String>,
    pub proved: Proved,
    /// A listing named a test of a file that no longer exists.
    pub gone: bool,
    /// The sources (`runner:root`) each node and level needed listed, and those whose listing failed.
    pub wants: BTreeMap<(String, String), BTreeSet<String>>,
    pub failed: BTreeSet<String>,
    /// The store refused a receipt this run wrote.
    pub refused: bool,
    /// The tests holding a stored result that is not a pass, read once.
    pub unsettled: BTreeSet<String>,
    /// Each picked node and level's tests ruling 39 left alone before anything was listed, with their stored passes.
    pub spared: BTreeMap<(String, String), Vec<(cjin_cases::TestCase, cjin_report::Answer)>>,
}

/// Proves the change at `ask.level` into `report`, whose exit it sets. Only the scope is looked at (ruling 30): each
/// zone the change touches (every zone, or the one named, with `full`), from its lowest level up to the level asked or
/// the top zone level, and, when the level asked is above the zones, the repository node. First each node and level
/// is decided: a receipt that matches its code and still holds is trusted (with `full`, only one that stands for
/// every test); otherwise its tests are picked. Then the runner roots the picks need are listed, once each; an
/// undeclared test file the change reaches is refused here, before anything runs. Each picked level's tests are judged
/// against their stored results, and the size of what will run is said at once (ruling 48). Then each node climbs its
/// levels: the picked tests are answered from stored results or run, and the receipt is written when every test of the
/// level holds; a level that does not hold blocks the levels above it, and so does a runner root it needed whose
/// listing failed. A receipt the store refuses makes the exit non-zero. With `plan`, the decisions and the size known
/// without listing are reported and nothing is listed, run or written. Err `3:` when Jin refuses, with the cause and
/// the fix; `4:` when it cannot run.
pub fn prove(world: &World, ask: &Ask, report: &mut Report) -> Result<Proved, String> {
    let scope = Scope::open(world, ask, &mut report.findings)?;
    let unsettled = if scope.changed.is_empty() { BTreeSet::new() } else { crate::failing::unsettled(world, &scope)? };
    let mut run = Run {
        world, ask, scope, decided: BTreeMap::new(), order: Vec::new(), listed: BTreeMap::new(), unlisted: Vec::new(), prepared: BTreeMap::new(), product: BTreeSet::new(),
        proved: Proved::default(), gone: false, wants: BTreeMap::new(), failed: BTreeSet::new(), refused: false, unsettled,
        spared: BTreeMap::new(),
    };
    let result = run.walk(report);
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    result?;
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    report.total_unknown = !run.failed.is_empty() || !run.unlisted.is_empty();
    report.exit = if run.gone && report.refusal.is_none() { 1 } else { cjin_report::finish::exit_code(report, run.proved.tracer_fault) };
    if run.refused && report.exit == 0 {
        report.exit = 1;
    }
    Ok(run.proved)
}

impl Run<'_> {
    /// The nodes in scope, each with its levels: the zones, then the repository node.
    fn nodes(&self) -> Vec<(String, Vec<String>)> {
        let mut nodes: Vec<(String, Vec<String>)> = self.scope.zones.iter().map(|z| (z.clone(), self.scope.zone_levels.clone())).collect();
        if self.scope.root {
            nodes.push((ROOT.to_string(), self.scope.repo_levels.clone()));
        }
        nodes
    }

    fn walk(&mut self, report: &mut Report) -> Result<(), String> {
        let nodes = self.nodes();
        if !self.scope.zones.is_empty() {
            report.findings.push("Ting cannot yet tell whether the change reaches a zone's public interface.".into());
        }
        for (id, levels) in &nodes {
            for level in levels {
                let mut decision = self.decide(id, level, report)?;
                if let Decision::Picked(picked) = &mut decision {
                    let changed = self.scope.changed.get(&(id.clone(), level.clone())).map(|c| c.files.clone()).unwrap_or_default();
                    let left = spare_unlisted(self.world, &self.scope, id, picked, &self.unsettled, &changed, &mut report.findings)?;
                    self.spared.insert((id.clone(), level.clone()), left);
                }
                self.decided.insert((id.clone(), level.clone()), decision);
                self.order.push((id.clone(), level.clone()));
            }
        }
        if self.ask.plan {
            report.plan = true;
            let unlistable = self.unlistable()?;
            let known = self.known(&self.undeclared_planned())?;
            self.plan(report, &unlistable, &known);
            let refused: Vec<String> = self.scope.touched_undeclared().into_iter().filter(|f| self.refused(f, &known))
                .map(|f| crate::declaration::declaration(self.world.top, &f, &self.world.config.levels)).collect();
            if !refused.is_empty() {
                report.refusal = Some(report.refusal.take().into_iter().chain(refused).collect::<Vec<_>>().join("\n"));
            }
            if !unlistable.is_empty() {
                let lines = unlistable.iter().map(|((id, level), why)| format!("{id} {level}: {why}"));
                report.refusal = Some(report.refusal.take().into_iter().chain(lines).collect::<Vec<_>>().join("\n"));
            }
            if !self.decided.is_empty() {
                let refused: BTreeSet<String> = known.keys().filter(|f| self.refused(f, &known)).cloned().collect();
                report.size = Some(self.plan_size(&refused)?);
            }
            return Ok(());
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        self.list(&borrowed, report)?;
        for (id, level) in self.order.clone() {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())).cloned() else { continue };
            if self.failed_for(&id, &level).is_none() {
                let stored = self.prepare(&id, &level, &picked, report)?;
                self.prepared.insert((id, level), stored);
            }
        }
        let size = self.size(report.held)?;
        (self.world.say)(&size);
        report.size = Some(size);
        let mut tops = Vec::new();
        let mut blocked = Vec::new();
        for (id, levels) in nodes.iter().filter(|(id, _)| id != ROOT) {
            match self.climb(id, levels, Vec::new(), report)? {
                Ok(top) => tops.extend(top),
                Err(why) => blocked.push(why),
            }
        }
        if let Some((_, levels)) = nodes.iter().find(|(id, _)| id == ROOT) {
            if !blocked.is_empty() {
                for level in levels {
                    report.not_run.push(format!("{ROOT} {level}: not run; {}.", blocked.join("; ")));
                }
                return Ok(());
            }
            self.climb(ROOT, levels, tops, report)?.ok();
        }
        Ok(())
    }

    /// Node `id` at `level` before anything runs: its receipt for the current code, when it still holds (and, with
    /// `full`, stands for every test) and no stored failure, error or dispute of a test of the node there answers for
    /// the code now (ruling 43), or the tests the change picks, with every such test among them.
    fn decide(&self, id: &str, level: &str, report: &mut Report) -> Result<Decision, String> {
        let world = self.world;
        let (code, _) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let failing = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        if let Some(receipt) = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))? {
            match broken(world, &receipt)? {
                None if !failing.is_empty() => {
                    let (test, outcome) = &failing[0];
                    let more = if failing.len() > 1 { format!(" and {} more", failing.len() - 1) } else { String::new() };
                    report.findings.push(format!("{id} {level}: receipt {} is not trusted: {test}{more} has a stored {outcome} for the code now.", &receipt.id()[..12]));
                }
                None if self.ask.full && !receipt.complete => {
                    report.findings.push(format!("{id} {level}: receipt {} stands only for the tests it holds; a full run does not trust it.", &receipt.id()[..12]));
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
        let mut picked = select(world, &self.scope, id, level, &changed, full, &mut report.findings)?;
        for (test, outcome) in failing {
            Selection::add(&mut picked.ids, &test, format!("{}{outcome} for the code now", crate::failing::STORED));
        }
        Ok(Decision::Picked(picked))
    }

    /// Each picked node and level that needs a runner root listed whose last listing failed for the files it holds
    /// now, with why: its tests cannot be known, so a plan refuses for it (ruling 78).
    fn unlistable(&self) -> Result<BTreeMap<(String, String), String>, String> {
        let mut out = BTreeMap::new();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            let roots: BTreeSet<String> = self.needed(id, picked).into_iter().map(|(runner, _, target)| format!("{runner}:{target}")).collect();
            for source in roots {
                if let Some(why) = self.listing_failed(&source)? {
                    out.entry((id.clone(), level.clone())).or_insert(format!(
                        "its tests cannot be known: the last listing of {source} failed for the files it holds now ({why}). Fix \
                         what stopped it; until then cjin prove refuses here too."
                    ));
                }
            }
        }
        Ok(out)
    }

    /// Says, for each node and level, the receipt that holds or what would run and why; nothing is listed or run. A
    /// node and level whose tests cannot be listed (`unlistable`) is said so, and one the change reaches only through
    /// files declaring no level is not yet known; neither is ever "no test" (ruling 78). A file declaring no level is
    /// judged by the runners' stored listings (`known`): one a proof would refuse is never said to run (its refusal is
    /// the plan's); one holding tests inside product code runs them (ruling 19); one a listing names no test in is
    /// not said; one no stored listing covers is not yet known (k13 review, item 1).
    fn plan(&self, report: &mut Report, unlistable: &BTreeMap<(String, String), String>, known: &BTreeMap<String, Known>) {
        let reached = |file: &String| self.scope.guessed.contains(file) || self.scope.reach.values().any(|r| r.tests.contains_key(file));
        let touched: BTreeSet<String> = self.scope.touched_undeclared().into_iter().filter(reached)
            .filter(|f| !self.refused(f, known) && !known.contains_key(f)).collect();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            if let Some(why) = unlistable.get(&(id.clone(), level.clone())) {
                report.planned.push(format!("{id} {level}: {why}"));
                continue;
            }
            let before = report.planned.len();
            if let Some(all) = &picked.all {
                report.planned.push(format!("{id} {level}: every test ({all})"));
            }
            let declared = |file: &&String| self.scope.declared.contains_key(*file);
            for (file, why) in picked.files.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", why.join(", ")));
            }
            let mut unknown = Vec::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !declared(file) && !self.refused(file, known)) {
                match known.get(file) {
                    Some(Known::Product) => report.planned.push(format!("{id} {level}: the tests inside product code in {file} ({})", why.join(", "))),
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

    /// The files declaring no level a plan judges: those the change touches and those a node and level picked.
    fn undeclared_planned(&self) -> BTreeSet<String> {
        let mut files = self.scope.touched_undeclared();
        for decision in self.decided.values() {
            if let Decision::Picked(picked) = decision {
                files.extend(picked.files.keys().chain(picked.uncertain.keys()).filter(|f| !self.scope.declared.contains_key(*f)).cloned());
            }
        }
        files
    }

    /// Whether `file`, declaring no level, makes a plan refuse with the line to add, as a proof does: a Rust test
    /// module in a file of its own (ruling 77), or a file the runners' stored listings name tests in that a proof
    /// refuses (`known`); its tests are never said to run (ruling 18).
    fn refused(&self, file: &str, known: &BTreeMap<String, Known>) -> bool {
        !self.scope.declared.contains_key(file) && (cjin_cases::is_test_module_file(file) || known.get(file) == Some(&Known::Refused))
    }

    /// Node `id` from the first of `levels` up: Ok with the receipt of the last level that holds, or Err with why a
    /// level did not hold; the levels above it are reported as not run.
    fn climb(&mut self, id: &str, levels: &[String], children: Vec<String>, report: &mut Report)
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

/// The plan's line for node `id` at `level` when the change reaches `files`, declaring no level, and no stored listing
/// says whether the runner lists tests in them.
fn not_yet_known(id: &str, level: &str, files: &[&str]) -> String {
    let names: Vec<&str> = files.iter().take(3).copied().collect();
    let more = if files.len() > 3 { format!(" and {} more", files.len() - 3) } else { String::new() };
    format!(
        "{id} {level}: not yet known: the change reaches {}{more}, declaring no level; a proof lists {} first and \
         refuses each one the runner lists tests in until it declares its level.",
        names.join(", "), if files.len() == 1 { "it" } else { "them" }
    )
}
