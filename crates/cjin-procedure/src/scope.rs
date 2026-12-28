use crate::current_declared::current_declared;
use crate::ting_error::ting_error;
use crate::declaration_edits::declaration_edits;
use crate::lost_result::lost_result;
use crate::outside_moved::outside_moved;
use crate::product_place::product_place;
use crate::{Ask, Declared, World};
use cjin_discovery::MissingStore;
use cjin_nodes::{Node, Tree, ROOT};
use cjin_repo::FileStates;
use cjin_cases::ToolFault;
use cjin_rows::ABSENT;
use cjin_runner::RunFault;
use cjin_store::Receipt;
use cjin_ting::{NotReady, Reach, TestFile, TingError};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default)]
pub(crate) struct Changed {
    pub files: Vec<String>,
    pub base: Vec<String>,
    pub outside: Vec<String>,
    pub receipt: Option<Receipt>,
}

pub(crate) struct Scope {
    pub no_ting: bool,
    pub tree: Tree,
    pub states: FileStates,
    pub left_out: BTreeSet<String>,
    pub tracked: BTreeSet<String>,
    pub left_out_folders: BTreeSet<String>,
    pub zone_levels: Vec<String>,
    pub repo_levels: Vec<String>,
    pub zones: Vec<String>,
    pub root: bool,
    pub changed: BTreeMap<(String, String), Changed>,
    pub declared: BTreeMap<String, String>,
    pub elsewhere: BTreeSet<String>,
    pub guessed: BTreeSet<String>,
    pub unread: BTreeMap<String, String>,
    pub undeclared: BTreeSet<String>,
    pub reach: BTreeMap<Vec<String>, Reach>,
    pub moved: BTreeSet<String>,
    declared_only: BTreeMap<String, bool>,
    per_file: RefCell<BTreeMap<String, BTreeSet<String>>>,
    whole_zone: RefCell<BTreeMap<String, BTreeMap<String, bool>>>,
    test_paths: RefCell<Option<BTreeSet<String>>>,
    until: std::time::Instant,
}

impl Scope {
    pub(crate) fn for_receipts(world: &World, missing: &MissingStore, ask: &Ask) -> Result<Scope, RunFault> {
        let (paths, read) = crate::sparse_paths::sparse_paths(world.repo, world.top, None);
        read.map_err(crate::git_fault::git_fault)?;
        let until = cjin_runner::ting_wait_end(None);
        Self::open(world, missing, ask, paths, until, false, false, false, &mut Vec::new(), &mut None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn open(
        world: &World, missing: &MissingStore, ask: &Ask, paths: crate::left_out_paths::LeftOutPaths, until: std::time::Instant, no_ting: bool, query_ting: bool,
        partial_base: bool, findings: &mut Vec<String>, touched: &mut Option<(Vec<String>, bool)>,
    ) -> Result<Scope, RunFault> {
        let levels = &world.config.levels;
        let at = levels.iter().position(|word| *word == ask.level).ok_or_else(|| {
            let (listed, path) = if levels.is_empty() {
                ("none".into(), "the levels line added to jin.toml: levels = [\"zut\", \"zit\", \"rit\"]".into())
            } else {
                (levels.join(", "), format!("cjin prove --level <{}>", levels.join("|")))
            };
            ToolFault::new("usage", path).error(&format!("{} is not one of the levels in jin.toml (levels: {listed}).", ask.level))
        })?;
        let states = world.repo.file_states(world.top).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
        let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != ABSENT).map(|(p, _)| p.clone()).collect();
        let tree = Tree::build(levels, &world.config.zones, &files);
        let top = tree.root().tier;
        let asked = &levels[..=at];
        let zone_levels: Vec<String> = asked.iter().filter(|l| tree.tier_of(l).is_some_and(|t| t < top)).cloned().collect();
        let repo_levels: Vec<String> = match ask.zone {
            Some(_) => Vec::new(),
            None => asked.iter().filter(|l| tree.tier_of(l) == Some(top)).cloned().collect(),
        };
        let candidates: Vec<String> = match &ask.zone {
            Some(name) => {
                let id = format!("zone:{name}");
                if tree.node(&id).is_none() {
                    let names: Vec<&str> = world.config.zones.iter().map(|z| z.name.as_str()).collect();
                    let path = if names.is_empty() { "without --zone".into() } else {
                        format!("cjin prove --level {} --zone <{}>", ask.level, names.join("|"))
                    };
                    return Err(RunFault::Failed(ToolFault::new("usage", path).error(&format!("jin.toml declares no zone {name} (zones: {}).", names.join(", ")))));
                }
                vec![id]
            }
            None => tree.children(ROOT).iter().map(|zone| zone.id.clone()).collect(),
        };
        let base = world.repo.file_states_at(world.top, &ask.base).map_err(|e| {
            let RunFault::Failed(text) = &e else { return e };
            let fault = ToolFault::new("git", format!("the same command once git answers for {}, or --base <a revision git knows>", ask.base));
            RunFault::Failed(fault.error(text.strip_prefix("3:").or_else(|| text.strip_prefix("4:")).unwrap_or(text)))
        })?;
        *touched = Some(crate::touched_zones::touched_zones(&world.config.zones, &states, &base, !repo_levels.is_empty()));
        let crate::left_out_paths::LeftOutPaths { left_out, tracked, folders: left_out_folders } = paths;
        let test_paths = (!query_ting).then(|| files.into_iter()
            .filter(|file| world.config.runners.iter().any(|runner| runner.lists(file))).collect());
        let mut scope = Scope {
            no_ting, left_out, tracked, left_out_folders,
            tree, states, zone_levels, repo_levels, zones: Vec::new(), root: false, changed: BTreeMap::new(),
            unread: BTreeMap::new(), undeclared: BTreeSet::new(), elsewhere: BTreeSet::new(),
            declared: BTreeMap::new(), guessed: BTreeSet::new(), reach: BTreeMap::new(), moved: BTreeSet::new(),
            declared_only: BTreeMap::new(), per_file: RefCell::default(), whole_zone: RefCell::default(), test_paths: RefCell::new(test_paths), until,
        };
        let edited: Vec<(String, String, String)> = scope.states.0.iter().filter(|(f, s)| base.0.get(*f).is_some_and(|b| b != *s))
            .map(|(f, s)| (f.clone(), base.file(f).to_string(), s.clone())).collect();
        scope.declared_only = scope.declaration_edits(world, edited)?;
        scope.moved = cjin_rows::changed_files(&base.0, &scope.states.0).into_iter()
            .filter(|f| scope.declared_only.get(f) != Some(&false)).collect();
        let ignored = if ask.include_ignored {
            Self::stored_cases(world, &crate::ignored::stored_ignored(world)?)
        } else {
            Vec::new()
        };
        let mut quiet = Vec::new();
        let mut lost = 0usize;
        for id in &candidates {
            let paths = scope.node(id).paths.clone();
            let levels = scope.zone_levels.clone();
            if ask.full || scope.moved.iter().any(|file| within(&paths, file))
                || scope.moved_since_receipt(world, id, &levels)? || ignored.iter().any(|case| scope.near(id, case)) {
                scope.zones.push(id.clone());
            } else if lost_result(world, missing, id, &levels)? {
                lost += 1;
                scope.zones.push(id.clone());
            } else {
                quiet.push(id.clone());
            }
        }
        if lost > 0 {
            findings.push(format!("{lost} zones with no changed file hold a receipt resting on a result that is no longer stored; they are visited."));
        }
        let levels = scope.repo_levels.clone();
        scope.root = !levels.is_empty() && (ask.full || !scope.moved.is_empty()
            || scope.moved_since_receipt(world, ROOT, &levels)? || !ignored.is_empty()
            || lost_result(world, missing, ROOT, &levels)?);
        let nothing = scope.zones.is_empty() && !scope.root;
        let unsettled = if nothing { scope.unsettled_in(world, &quiet, !levels.is_empty())? } else { Vec::new() };
        let failing: Vec<String> = quiet.iter().filter(|zone| unsettled.iter().any(|case| scope.near(zone, case))).cloned().collect();
        if !failing.is_empty() {
            findings.push(format!(
                "{} zones with no changed file hold a stored result that is not a pass; they are visited, so a failure that still \
                 answers for their code is checked.", failing.len()
            ));
        }
        scope.zones = candidates.iter().filter(|id| scope.zones.contains(id) || failing.contains(id)).cloned().collect();
        let untouched = quiet.len() - failing.len();
        scope.root |= !levels.is_empty() && !unsettled.is_empty();
        for id in scope.zones.clone() {
            for level in scope.zone_levels.clone() {
                let changed = scope.changed_at(world, &id, &level, &base, partial_base)?;
                scope.changed.insert((id.clone(), level), changed);
            }
        }
        if scope.root {
            for level in scope.repo_levels.clone() {
                let changed = scope.changed_at(world, ROOT, &level, &base, partial_base)?;
                scope.changed.insert((ROOT.to_string(), level), changed);
            }
        }
        if untouched > 0 {
            findings.push(format!("{untouched} zones have no changed file and were not visited."));
        }
        let unzoned = scope.tree.unzoned().len();
        if unzoned > 0 {
            findings.push(format!("{unzoned} files lie in no zone; they belong to the repository node only."));
        }
        if scope.zones.is_empty() && !scope.root {
            findings.push(format!("nothing changed against {} or against any receipt; nothing to prove.", ask.base));
        }
        scope.ask_ting(world, query_ting, findings)?;
        Ok(scope)
    }

    fn unsettled_in(&self, world: &World, quiet: &[String], top: bool) -> Result<Vec<cjin_cases::TestCase>, String> {
        if quiet.is_empty() && !top {
            return Ok(Vec::new());
        }
        let paths: Vec<&String> = quiet.iter().flat_map(|zone| self.node(zone).paths.iter()).collect();
        let prefixes = crate::failing::prefixes_of(world, &paths, top);
        let found = crate::unsettled_among::unsettled_among(world, &prefixes)?;
        Ok(Self::stored_cases(world, &found))
    }

    fn stored_cases(world: &World, ids: &BTreeSet<String>) -> Vec<cjin_cases::TestCase> {
        ids.iter().filter_map(|test| world.config.runners.iter().find_map(|runner| cjin_cases::TestCase::parse(test, runner))).collect()
    }

    /// The node with `id`.
    pub(crate) fn node(&self, id: &str) -> &Node {
        self.tree.node(id).unwrap_or_else(|| self.tree.root())
    }

    /// The zones holding any of `files`, by id, each file placed by the paths its zone is declared with, so a deleted
    /// file still belongs to its zone.
    pub(crate) fn zones_of(&self, files: &[String]) -> Vec<String> {
        let zones: BTreeSet<String> = files.iter().filter_map(|f| self.zone_of(f)).collect();
        zones.into_iter().collect()
    }

    pub(crate) fn zone_of(&self, file: &str) -> Option<String> {
        cjin_nodes::zone_of(&self.tree, file)
    }

    /// What `file` holds now, as a worktree row's state: its bytes on disk, or, for a file a sparse checkout leaves
    /// out, its git index entry; never its absence on disk.
    pub(crate) fn file_now(&self, world: &World, file: &str) -> String {
        crate::claimed::file_now(&self.states, world.rows, file)
    }

    pub(crate) fn admits(&self, file: &str, level: Option<&str>) -> bool {
        if self.zones.iter().any(|zone| within(&self.node(zone).paths, file)) {
            return true;
        }
        let zoned = self.zone_of(file).is_some();
        self.root && (!zoned || level.is_some_and(|l| self.tree.tier_of(l) == Some(self.tree.root().tier)))
    }

    /// The files in scope that declare no level and that the change touches, whether or not Ting guessed them test
    /// files: Ting reaches them from a change in scope, or they are themselves new or changed. Each is listed whatever
    /// else is picked, so a file in which the runner lists tests is refused before anything runs (ruling 31).
    pub(crate) fn touched_undeclared(&self) -> BTreeSet<String> {
        let mut touched: BTreeSet<String> = self.reach.values().flat_map(|reach| reach.tests.keys()).cloned().collect();
        touched.extend(self.changed.values().flat_map(|c| c.files.iter()).cloned());
        touched.extend(self.moved.iter().cloned());
        touched.retain(|f| !self.declared.contains_key(f) && self.admits(f, None) && self.states.file(f) != ABSENT);
        touched
    }

    pub(crate) fn touches(&self, file: &str) -> bool {
        self.reach.values().any(|reach| reach.tests.contains_key(file)) || self.moved.contains(file)
            || self.changed.values().any(|c| c.files.iter().any(|f| f == file))
    }

    /// Whether the test `case`, told from its id alone, may belong to a node in scope: every test may belong to the
    /// repository node when it is in scope; otherwise its path shares files with a zone in scope.
    pub(crate) fn may_hold(&self, case: &cjin_cases::TestCase) -> bool {
        self.root || self.zones.iter().any(|zone| self.near(zone, case))
    }

    /// Whether runner root `root` and node `id` share files: the root lies in the node, or encloses a path the node
    /// is declared with (every root shares the repository node's).
    pub(crate) fn overlaps(&self, id: &str, root: &str) -> bool {
        id == ROOT || root.is_empty() || within(&self.node(id).paths, root)
            || self.node(id).paths.iter().any(|p| within(&[root.to_string()], p))
    }

    /// Whether the test `case`, told from its id alone, may belong to node `id`: its file (pytest) or its package's
    /// folder (cargo) shares files with the node. Nothing is listed, built or asked of a runner.
    pub(crate) fn near(&self, id: &str, case: &cjin_cases::TestCase) -> bool {
        self.overlaps(id, &crate::cases::id_path(case))
    }

    pub(crate) fn owns(&self, id: &str, level: &str, file: &str) -> bool {
        if file.ends_with('/') {
            return self.target_level(file).as_deref() == Some(level) && self.target_owner(file, level).is_some_and(|owner| owner == id);
        }
        self.declared.get(file).is_some_and(|l| l == level) && self.tree.owner(file, level).is_ok_and(|owner| owner.id == id)
    }

    pub(crate) fn target_level(&self, file: &str) -> Option<String> {
        crate::target_level::target_level(&self.tree, file, &self.declared)
    }

    fn target_owner(&self, file: &str, level: &str) -> Option<String> {
        crate::target_owner::target_owner(&self.tree, file, level)
    }

    pub(crate) fn owns_product(&self, id: &str, level: &str, file: &str) -> bool {
        if file.ends_with('/') {
            return self.target_level(file).is_none() && self.runs_undeclared(id, level, file);
        }
        !self.declared.contains_key(file)
            && product_place(&self.tree, file).is_some_and(|(owner, lowest)| owner == id && lowest == level)
    }

    /// The code hash of the node with `id`, and its files with their states.
    pub(crate) fn code(&self, id: &str) -> (String, BTreeMap<String, String>) {
        let node = self.node(id);
        let paths = if id == ROOT { vec![String::new()] } else { node.paths.clone() };
        let files = node.files.iter().map(|f| (f.clone(), self.states.file(f).to_string())).collect();
        (self.states.code_hash(&paths), files)
    }

    fn ask_reach(&self, world: &World, files: &[String]) -> Result<Reach, RunFault> {
        let fail = |error: TingError| ting_error(error, world.top);
        let mut reach = world.ting.reach(files).map_err(fail)?;
        if matches!(reach.not_ready(&self.left_out), Some(NotReady::Stale(_))) {
            world.ting.check_fresh(self.until, &self.left_out).map_err(fail)?;
            reach = world.ting.reach(files).map_err(fail)?;
        }
        if let Some(reason) = reach.not_ready(&self.left_out) {
            return Err(fail(TingError::NotReady(reason)));
        }
        if !reach.complete && reach.notes.is_empty() {
            return Err(fail(TingError::NotReady(NotReady::Incomplete("its answer was not complete".into()))));
        }
        Ok(reach)
    }

    pub(crate) fn reach_of(&self, world: &World, file: &str) -> Result<std::cell::Ref<'_, BTreeSet<String>>, RunFault> {
        if !self.per_file.borrow().contains_key(file) {
            let tests = if self.no_ting {
                let zone = self.zone_of(file);
                self.declared.iter().filter(|(test, level)| {
                    self.tree.tier_of(level) == Some(self.tree.root().tier) || zone.is_some() && self.zone_of(test) == zone
                }).map(|(test, _)| test.clone()).collect()
            } else {
                self.ask_reach(world, &[file.to_owned()])?.tests.into_keys().collect()
            };
            self.per_file.borrow_mut().insert(file.to_owned(), tests);
        }
        Ok(std::cell::Ref::map(self.per_file.borrow(), |cache| &cache[file]))
    }

    pub(crate) fn reaching(&self, world: &World, set: &[String], test: &str) -> Result<Vec<String>, RunFault> {
        let mut out = Vec::new();
        for file in set {
            if self.reach_of(world, file)?.contains(test) {
                out.push(file.clone());
            }
        }
        Ok(out)
    }

    pub(crate) fn zone_reach(&self, world: &World, zone: &str) -> Result<BTreeMap<String, bool>, RunFault> {
        if self.no_ting {
            return Ok(BTreeMap::new());
        }
        if let Some(reached) = self.whole_zone.borrow().get(zone) {
            return Ok(reached.clone());
        }
        let files = self.node(zone).files.clone();
        let reach = self.ask_reach(world, &files)?;
        let reached: BTreeMap<String, bool> = reach.tests.into_keys().map(|test| {
            let sure = !reach.uncertain.contains(&test);
            (test, sure)
        }).collect();
        self.whole_zone.borrow_mut().insert(zone.to_string(), reached.clone());
        Ok(reached)
    }

    fn moved_since_receipt(&self, world: &World, id: &str, levels: &[String]) -> Result<bool, String> {
        let (_, now) = self.code(id);
        for level in levels {
            if let Some(stored) = world.store.latest_states(id, level).map_err(|e| format!("4:{e}"))? {
                if !cjin_rows::changed_files(&stored.files, &now).is_empty()
                    || stored.outside.iter().any(|(path, hash)| outside_moved(world.rows, path, hash)) {
                    return Ok(true);
                }
            }
            let Some(receipt) = world.store.latest_receipt(id, level).map_err(|e| format!("4:{e}"))? else { continue };
            if crate::config_moved::config_moved(world, &receipt)?.is_some() {
                return Ok(true);
            }
            if !world.config.caller_env.is_empty() && crate::caller_env_moved::caller_env_moved(world, &receipt)?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn changed_at(&self, world: &World, id: &str, level: &str, base: &FileStates, partial_base: bool) -> Result<Changed, RunFault> {
        let (code, now) = self.code(id);
        let receipt = world.store.latest_receipt(id, level).map_err(|e| format!("4:{e}"))?;
        let node = self.node(id);
        let inside = crate::place_cover::place_cover(id, &node.paths);
        let moved = |receipt| crate::moved_since::moved_since(
            receipt, &now, base, &inside, &|f| self.declared_only.get(f) != Some(&false), world.rows,
        );
        let Some(stored) = receipt.as_ref() else {
            return self.unreceipted(world, id, level, &now, moved(None));
        };
        let (mut files, outside) = moved(Some(stored));
        let edited = files.iter().map(|f| (f.clone(), stored.files.get(f).cloned().unwrap_or_else(|| "-".into()), self.states.file(f).to_string())).collect();
        let only = self.unmoved_here(world, id, level, edited)?;
        files.retain(|f| !only.contains(f));
        let base = if partial_base && (!stored.complete || (!cjin_rows::never_equal(&code)
            && world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))?.is_some_and(|r| !r.complete))) {
            self.unreceipted(world, id, level, &now, moved(None))?.files
        } else {
            Vec::new()
        };
        Ok(Changed { files, outside, base, receipt })
    }

    fn unreceipted(&self, world: &World, id: &str, level: &str, now: &BTreeMap<String, String>,
        (mut files, outside): (Vec<String>, Vec<String>)) -> Result<Changed, RunFault> {
        let levels: Vec<String> = world.config.levels.iter().filter(|l| *l != level).cloned().collect();
        let mut since: BTreeMap<String, String> = BTreeMap::new();
        for other in &levels {
            if let Some(receipt) = world.store.latest_receipt(id, other).map_err(|e| format!("4:{e}"))? {
                for file in receipt.changed(now) {
                    let then = receipt.files.get(&file).cloned().unwrap_or_else(|| ABSENT.to_string());
                    since.entry(file).or_insert(then);
                }
            }
        }
        if !since.is_empty() {
            let tests = self.test_files(world)?;
            since.retain(|file, _| tests.contains(file));
        }
        if !since.is_empty() {
            let states = since.keys().map(|file| (file.clone(), self.states.file(file).to_string())).collect();
            let here = current_declared(world.repo, world.top, &world.config.levels, &states)?;
            since.retain(|file, _| matches!(here.get(file), Some(Declared::Listed(w)) if w == level));
            let then = crate::declared_levels::declared_levels(world.repo, world.top, &world.config.levels, &since)?;
            files.extend(since.into_keys().filter(|file| !matches!(then.get(file), Some(Declared::Listed(w)) if w == level)));
            files.sort();
            files.dedup();
        }
        Ok(Changed { files, outside, ..Changed::default() })
    }

    fn test_files(&self, world: &World) -> Result<BTreeSet<String>, RunFault> {
        if let Some(paths) = self.test_paths.borrow().as_ref() {
            return Ok(paths.clone());
        }
        let files = match world.ting.test_files(&self.left_out) {
            Err(error @ TingError::NotReady(NotReady::Stopped(..))) => return Err(ting_error(error, world.top)),
            Err(error @ TingError::NotReady(_)) => self.listed_past_left_out(world, error)?,
            listed => listed.map_err(|error| ting_error(error, world.top))?,
        };
        let paths: BTreeSet<String> = files.into_iter().map(|file| file.path).collect();
        *self.test_paths.borrow_mut() = Some(paths.clone());
        Ok(paths)
    }

    fn listed_past_left_out(&self, world: &World, original: TingError) -> Result<Vec<TestFile>, RunFault> {
        let listing = match world.ting.test_listing(&self.left_out) {
            Ok(listing) => listing,
            Err(error) => return Err(match ting_error(error, world.top) {
                stop @ RunFault::Stopped(..) => stop,
                RunFault::Failed(_) => ting_error(original, world.top),
            }),
        };
        let stale = Reach { stale: listing.stale, ..Reach::default() };
        (!stale.stale.is_empty() && stale.not_ready(&self.left_out).is_none()).then_some(listing.files)
            .ok_or_else(|| ting_error(original, world.top))
    }

    pub(crate) fn declaration_edits(&self, world: &World, edited: Vec<(String, String, String)>) -> Result<BTreeMap<String, bool>, RunFault> {
        if edited.is_empty() {
            return Ok(BTreeMap::new());
        }
        let paths = self.test_files(world)?;
        let tests: Vec<(String, String, String)> = edited.into_iter().filter(|(f, _, _)| paths.contains(f)).collect();
        declaration_edits(world.repo, world.top, &tests)
    }

    pub(crate) fn runs_undeclared(&self, id: &str, level: &str, file: &str) -> bool {
        !self.declared.contains_key(file) && !self.elsewhere.contains(file) && self.admits(file, Some(level))
            && crate::places::places(&self.tree, file, &Declared::Undeclared)
                .iter().any(|(node, word)| node == id && word == level)
    }

    pub(crate) fn level_line(&self, top: &std::path::Path, file: &str, levels: &[String]) -> String {
        self.unread.get(file).cloned().unwrap_or_else(|| crate::declaration::declaration(top, file, levels))
    }

    fn collect_reach(&mut self, world: &World, findings: &mut Vec<String>) -> Result<(), RunFault> {
        let sets: BTreeSet<Vec<String>> = self.changed.values().flat_map(|c| [&c.files, &c.base]).filter(|f| !f.is_empty()).cloned().collect();
        let mut remarks = BTreeSet::new();
        for set in sets {
            let reach = self.ask_reach(world, &set)?;
            remarks.extend(reach.remarks());
            self.reach.insert(set, reach);
        }
        findings.extend(remarks.into_iter().map(|remark| format!("{}{remark}", ting_text!(prefix))));
        Ok(())
    }

    fn ask_ting(&mut self, world: &World, query_ting: bool, findings: &mut Vec<String>) -> Result<(), RunFault> {
        if self.changed.is_empty() && self.moved.is_empty() {
            return Ok(());
        }
        let levels = &world.config.levels;
        let top = self.tree.root().tier;
        let above = levels.iter().find(|l| self.tree.tier_of(l) == Some(top)).map(String::as_str);
        let states = self.test_files(world)?.into_iter().filter(|f| self.admits(f, above))
            .map(|f| (f.clone(), self.states.file(&f).to_string())).collect();
        for (path, declared) in current_declared(world.repo, world.top, levels, &states)? {
            let level = match &declared {
                Declared::Listed(word) => Some(word.as_str()),
                _ => None,
            };
            if !self.admits(&path, level) {
                if level.is_some() {
                    self.elsewhere.insert(path);
                }
                continue;
            }
            self.record_declaration(path, declared, levels, above, query_ting);
        }
        if self.changed.is_empty() {
            self.declared.clear();
            self.elsewhere.clear();
            self.guessed.clear();
            self.unread.clear();
        }
        if query_ting {
            self.collect_reach(world, findings)?;
        }
        Ok(())
    }

    fn record_declaration(&mut self, path: String, declared: Declared, levels: &[String], above: Option<&str>, query_ting: bool) {
        match declared {
            Declared::Undeclared if query_ting => { self.guessed.insert(path); }
            Declared::Undeclared => {}
            Declared::Unlisted(word) => {
                let line = crate::unknown_level::unknown_level(&path, &word, levels);
                self.unread.insert(path, line);
            }
            Declared::Listed(word) if crate::runs_at::runs_at(&self.tree, &path, &declared) => {
                self.declared.insert(path, word);
            }
            Declared::Listed(word) => {
                let line = crate::unzoned_level::unzoned_level(&path, &word, above);
                self.unread.insert(path, line);
            }
        }
    }
}

/// Whether `file` is one of `paths` or lies inside one, by whole path parts; the empty path (the top) holds every
/// file. Paths are written as `cjin_cases::normal_path` writes them.
pub(crate) fn within(paths: &[String], file: &str) -> bool {
    paths.iter().any(|p| cjin_cases::path_within(p, file))
}
