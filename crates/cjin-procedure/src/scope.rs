//! What one proof looks at, worked out before anything runs (ruling 30): the zones the change touches (a file differs
//! from the base revision or from the state the zone's newest receipt stored) and, when the level asked is above the
//! zones, the repository node; the files changed in each at each level; Ting's declarations
//! inside them; Ting's reach from their changes. Nothing outside is read, checked or refused.
use crate::declaration_only::declaration_edits;
use crate::{Ask, World};
use cjin_nodes::{Node, Tree, ROOT};
use cjin_repo::FileStates;
use cjin_report::ToolFault;
use cjin_rows::{Row, ABSENT, OUT};
use cjin_store::Receipt;
use cjin_ting::{Reach, TestFile};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// The files of one node at one level that changed: against its newest receipt at that level, the files whose state
/// differs from the one it stored, and its declared outside files whose bytes differ; with no receipt, the files
/// that differ from the base revision.
#[derive(Debug, Clone, Default)]
pub(crate) struct Changed {
    pub files: Vec<String>,
    pub outside: Vec<String>,
    pub receipt: Option<Receipt>,
}

/// The scope of one proof.
pub(crate) struct Scope {
    pub tree: Tree,
    pub states: FileStates,
    pub left_out: BTreeSet<String>,
    pub tracked: BTreeSet<String>,
    /// The zone levels and the repository levels asked for, lowest first.
    pub zone_levels: Vec<String>,
    pub repo_levels: Vec<String>,
    /// The zones the change touches (every zone, or the one named, with `--full`), by id.
    pub zones: Vec<String>,
    /// Whether the repository node is in scope: the level asked is above the zones and something changed.
    pub root: bool,
    /// Every node and level in scope with its changed files.
    pub changed: BTreeMap<(String, String), Changed>,
    /// The test files inside the scope that declare a level, with the level.
    pub declared: BTreeMap<String, String>,
    /// The files inside the scope Ting lists by their path alone, with no declaration: test files only when the
    /// runner lists tests in them (ruling 31).
    pub guessed: BTreeSet<String>,
    /// Ting's reach from each distinct set of changed files in scope.
    pub reach: BTreeMap<Vec<String>, Reach>,
    /// The files that differ from the base revision, less those whose only edit is their declaration line (ruling 75).
    pub moved: BTreeSet<String>,
    /// The files whose only edit since the base revision is their declaration line, each with whether it names
    /// another level now.
    declared_only: BTreeMap<String, bool>,
    /// Ting's reach from each changed file alone, asked only when a stored result needs it (ruling 32).
    per_file: RefCell<BTreeMap<String, BTreeSet<String>>>,
    /// Ting's reach from all the files of a zone, asked only for the tests above the zones (ruling 8).
    whole_zone: RefCell<BTreeMap<String, BTreeMap<String, bool>>>,
    /// Ting's test files, asked once, and only when a file differs.
    ting_files: RefCell<Option<Vec<TestFile>>>,
}

impl Scope {
    pub(crate) fn open(world: &World, ask: &Ask, findings: &mut Vec<String>) -> Result<Scope, String> {
        let levels = &world.config.levels;
        let at = levels.iter().position(|word| *word == ask.level).ok_or_else(|| {
            let (listed, path) = if levels.is_empty() {
                ("none".into(), "the levels line added to jin.toml: levels = [\"zut\", \"zit\", \"rit\"]".into())
            } else {
                (levels.join(", "), format!("cjin prove --level <{}>", levels.join("|")))
            };
            ToolFault::new("usage", path).error(&format!("{} is not one of the levels in jin.toml (levels: {listed}).", ask.level))
        })?;
        let states = world.repo.file_states(world.top).map_err(|e| format!("4:{e}"))?;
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
                    return Err(ToolFault::new("usage", path).error(&format!("jin.toml declares no zone {name} (zones: {}).", names.join(", "))));
                }
                vec![id]
            }
            None => tree.children(ROOT).iter().map(|zone| zone.id.clone()).collect(),
        };
        let base = world.repo.file_states_at(world.top, &ask.base).map_err(|e| {
            ToolFault::new("git", format!("the same command once git answers for {}, or --base <a revision git knows>", ask.base))
                .error(e.strip_prefix("3:").or_else(|| e.strip_prefix("4:")).unwrap_or(&e))
        })?;
        let left_out = world.repo.left_out_files(world.top).map_err(|e| format!("4:{e}"))?;
        let tracked = crate::tracked_files::tracked_files(world.repo, world.top, &left_out)?;
        let mut scope = Scope {
            left_out, tracked,
            tree, states, zone_levels, repo_levels, zones: Vec::new(), root: false, changed: BTreeMap::new(),
            declared: BTreeMap::new(), guessed: BTreeSet::new(), reach: BTreeMap::new(), moved: BTreeSet::new(),
            declared_only: BTreeMap::new(), per_file: RefCell::default(), whole_zone: RefCell::default(), ting_files: RefCell::default(),
        };
        let edited: Vec<(String, String, String)> = scope.states.0.iter().filter(|(f, s)| base.0.get(*f).is_some_and(|b| b != *s))
            .map(|(f, s)| (f.clone(), base.file(f).to_string(), s.clone())).collect();
        scope.declared_only = scope.declaration_edits(world, edited)?;
        scope.moved = scope.states.0.iter().filter(|(f, s)| base.0.get(*f) != Some(*s) && scope.declared_only.get(*f) != Some(&false))
            .map(|(f, _)| f.clone()).chain(base.0.keys().filter(|f| !scope.states.0.contains_key(*f)).cloned()).collect();
        let mut quiet = Vec::new();
        for id in &candidates {
            let paths = scope.node(id).paths.clone();
            let levels = scope.zone_levels.clone();
            if ask.full || scope.moved.iter().any(|file| within(&paths, file)) || scope.moved_since_receipt(world, id, &levels)? {
                scope.zones.push(id.clone());
            } else {
                quiet.push(id.clone());
            }
        }
        let levels = scope.repo_levels.clone();
        scope.root = !levels.is_empty() && (ask.full || !scope.moved.is_empty() || scope.moved_since_receipt(world, ROOT, &levels)?);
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
                let changed = scope.changed_at(world, &id, &level, &base)?;
                scope.changed.insert((id.clone(), level), changed);
            }
        }
        if scope.root {
            for level in scope.repo_levels.clone() {
                let changed = scope.changed_at(world, ROOT, &level, &base)?;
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
        scope.ask_ting(world, ask.zone.is_some(), findings)?;
        Ok(scope)
    }

    /// The tests holding a stored result that is not a pass, told from their ids alone, that may belong to one of the
    /// zones `quiet` or, with `top`, to any node. Asked only when no file changed against the base or any receipt (the
    /// base moved past every edit), so that a stored failure that still answers for the code is checked before nothing
    /// is said to need proving (ruling 43); otherwise only the zones the change touches are looked at (ruling 30). The
    /// store is asked once, only for the ids those nodes' tests can start with.
    fn unsettled_in(&self, world: &World, quiet: &[String], top: bool) -> Result<Vec<cjin_cases::TestCase>, String> {
        if quiet.is_empty() && !top {
            return Ok(Vec::new());
        }
        let paths: Vec<&String> = quiet.iter().flat_map(|zone| self.node(zone).paths.iter()).collect();
        let prefixes = crate::failing::prefixes_of(world, &paths, top);
        let found = world.store.unsettled_among(&prefixes).map_err(|e| format!("4:{e}"))?;
        Ok(found.iter().filter_map(|test| world.config.runners.iter().find_map(|runner| cjin_cases::TestCase::parse(test, runner))).collect())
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

    /// The zone whose declared paths hold `file` (the narrowest, when declared paths nest), by id; None for a file
    /// in no zone. Whether the file exists does not matter.
    pub(crate) fn zone_of(&self, file: &str) -> Option<String> {
        self.tree.children(ROOT).into_iter()
            .filter_map(|zone| zone.paths.iter().filter(|p| within(std::slice::from_ref(*p), file)).map(String::len).max().map(|n| (n, zone)))
            .max_by_key(|(n, _)| *n)
            .map(|(_, zone)| zone.id.clone())
    }

    /// What `file` holds now, as a worktree row's state: its bytes on disk, or, for a file a sparse checkout leaves
    /// out, its git index entry; never its absence on disk.
    pub(crate) fn file_now(&self, world: &World, file: &str) -> String {
        crate::claimed::file_now(&self.states, world.rows, file)
    }

    /// Whether Ting's entry for `file`, declaring `level` (None: no declaration), is looked at (ruling 30): a file in a
    /// zone in scope; with the repository node in scope, a file in no zone or one declaring a level above the zones.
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

    /// Whether `file`, declaring no level, is touched by the change (`touched_undeclared`).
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

    /// Whether `file` is a test file declaring `level` that belongs to node `id` at that level.
    /// A test Ting could not place in a file (`file` is its test target's folder with a trailing `/`) belongs to node
    /// `id` at the level its target's declared test files share (ruling 81).
    pub(crate) fn owns(&self, id: &str, level: &str, file: &str) -> bool {
        if file.ends_with('/') {
            return self.target_level(file).is_ok_and(|l| l == level) && self.target_owner(file, level).is_some_and(|owner| owner == id);
        }
        self.declared.get(file).is_some_and(|l| l == level) && self.tree.owner(file, level).is_ok_and(|owner| owner.id == id)
    }

    /// The level of a test Ting could not place in a file, which belongs to its test target as a whole (`file`, the
    /// target's folder with a trailing `/`, ruling 81): the level every declared test file inside the folder shares.
    /// Err with the levels they declare when they differ, or with none when no file there declares one.
    pub(crate) fn target_level(&self, file: &str) -> Result<String, Vec<String>> {
        let folder = [file.trim_end_matches('/').to_string()];
        let levels: BTreeSet<&String> = self.declared.iter().filter(|(f, _)| within(&folder, f)).map(|(_, l)| l).collect();
        match levels.iter().collect::<Vec<_>>().as_slice() {
            [one] => Ok((**one).clone()),
            _ => Err(levels.into_iter().cloned().collect()),
        }
    }

    /// The node holding the test target whose folder is `file` (with its trailing `/`) at `level`, by id: the node
    /// holding a file inside the folder.
    fn target_owner(&self, file: &str, level: &str) -> Option<String> {
        let folder = [file.trim_end_matches('/').to_string()];
        let inside = self.tree.root().files.iter().find(|f| within(&folder, f))?;
        self.tree.owner(inside, level).ok().map(|owner| owner.id.clone())
    }

    /// Whether `file` belongs to node `id` at `level` as a file of product code holding tests: they are tests of
    /// the lowest level, of their own file, and belong to the node holding it at that level (ruling 19).
    pub(crate) fn owns_product(&self, id: &str, level: &str, file: &str) -> bool {
        let lowest = self.tree.levels().first().is_some_and(|l| l == level);
        if file.ends_with('/') {
            return lowest && self.target_level(file).is_err_and(|levels| levels.is_empty()) && self.target_owner(file, level).is_some_and(|owner| owner == id);
        }
        lowest && !self.declared.contains_key(file) && self.tree.owner(file, level).is_ok_and(|owner| owner.id == id)
    }

    /// The code hash of the node with `id`, and its files with their states.
    pub(crate) fn code(&self, id: &str) -> (String, BTreeMap<String, String>) {
        let node = self.node(id);
        let paths = if id == ROOT { vec![String::new()] } else { node.paths.clone() };
        let files = node.files.iter().map(|f| (f.clone(), self.states.file(f).to_string())).collect();
        (self.states.code_hash(&paths), files)
    }

    pub(crate) fn reach_of(&self, world: &World, file: &str) -> Result<std::cell::Ref<'_, BTreeSet<String>>, String> {
        if !self.per_file.borrow().contains_key(file) {
            let reach = world.ting.reach(&[file.to_owned()]).map_err(|e| format!("3:{e}"))?;
            crate::usable::usable(world.top, &reach, &self.left_out)?;
            self.per_file.borrow_mut().insert(file.to_owned(), reach.tests.into_keys().collect());
        }
        Ok(std::cell::Ref::map(self.per_file.borrow(), |cache| &cache[file]))
    }

    pub(crate) fn reaching(&self, world: &World, set: &[String], test: &str) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in set {
            if self.reach_of(world, file)?.contains(test) {
                out.push(file.clone());
            }
        }
        Ok(out)
    }

    /// The test files Ting reaches from any file of the zone `zone`, each with whether Ting is sure of the reach (false:
    /// only through uncertain edges), asked of Ting once.
    pub(crate) fn zone_reach(&self, world: &World, zone: &str) -> Result<BTreeMap<String, bool>, String> {
        if let Some(reached) = self.whole_zone.borrow().get(zone) {
            return Ok(reached.clone());
        }
        let files = self.node(zone).files.clone();
        let reach = world.ting.reach(&files).map_err(|e| format!("3:{e}"))?;
        crate::usable::usable(world.top, &reach, &self.left_out)?;
        let reached: BTreeMap<String, bool> = reach.tests.into_keys().map(|test| {
            let sure = !reach.uncertain.contains(&test);
            (test, sure)
        }).collect();
        self.whole_zone.borrow_mut().insert(zone.to_string(), reached.clone());
        Ok(reached)
    }

    /// Whether a file of node `id` differs from the state its newest receipt at one of `levels` stored, or a declared
    /// outside file it carries has other bytes now (ruling 20): the change is taken against a node's receipt, so a
    /// commit made without proving still touches it. Only the states are compared; nothing else of the receipt is read.
    fn moved_since_receipt(&self, world: &World, id: &str, levels: &[String]) -> Result<bool, String> {
        let (_, now) = self.code(id);
        for level in levels {
            if let Some(stored) = world.store.latest_states(id, level).map_err(|e| format!("4:{e}"))? {
                let edited = now.iter().any(|(path, state)| stored.files.get(path) != Some(state));
                let gone = stored.files.keys().any(|path| !now.contains_key(path));
                if edited || gone || stored.outside.iter().any(|(path, hash)| outside_moved(world, path, hash)) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The files of node `id` changed at `level`, against its newest receipt there or, with none, the base revision; a
    /// test file whose only edit is its declaration line is not among them (ruling 75), unless it names another level
    /// now: its tests moved between levels, so the level they moved to picks them even with no receipt (k13 review).
    /// With no receipt, a test file declaring `level` now that declared another level, or none, in the node's newest
    /// receipt at another level is among them too, so a level move already committed still reaches the level it moved
    /// to; a file that only changed since that receipt is not (k14 review).
    fn changed_at(&self, world: &World, id: &str, level: &str, base: &FileStates) -> Result<Changed, String> {
        let (_, now) = self.code(id);
        let receipt = world.store.latest_receipt(id, level).map_err(|e| format!("4:{e}"))?;
        if let Some(receipt) = receipt {
            let outside = receipt.outside.iter().filter(|(path, hash)| outside_moved(world, path, hash)).map(|(path, _)| path.clone()).collect();
            let changed = receipt.changed(&now);
            let edited = changed.iter().map(|f| (f.clone(), receipt.files.get(f).cloned().unwrap_or_else(|| "-".into()), self.states.file(f).to_string())).collect();
            let only = self.declaration_only(world, edited, false)?;
            let files = changed.into_iter().filter(|f| !only.contains(f)).collect();
            return Ok(Changed { files, outside, receipt: Some(receipt) });
        }
        let node = self.node(id);
        let inside = |file: &str| id == ROOT || within(&node.paths, file);
        let mut files: BTreeSet<String> = now.iter().filter(|(f, s)| base.0.get(*f) != Some(*s) && self.declared_only.get(*f) != Some(&false))
            .map(|(f, _)| f.clone()).collect();
        files.extend(base.0.keys().filter(|f| inside(f) && !now.contains_key(*f)).cloned());
        let levels: Vec<String> = world.config.levels.iter().filter(|l| *l != level).cloned().collect();
        let mut since: BTreeMap<String, String> = BTreeMap::new();
        for other in &levels {
            if let Some(receipt) = world.store.latest_receipt(id, other).map_err(|e| format!("4:{e}"))? {
                for file in receipt.changed(&now) {
                    let then = receipt.files.get(&file).cloned().unwrap_or_else(|| ABSENT.to_string());
                    since.entry(file).or_insert(then);
                }
            }
        }
        if !since.is_empty() {
            let here: BTreeSet<String> = self.test_files(world)?.into_iter().filter(|f| f.level.as_deref() == Some(level)).map(|f| f.path).collect();
            since.retain(|file, _| here.contains(file));
            let then = crate::declaration_only::declared_levels(world, &since);
            files.extend(since.into_keys().filter(|file| then.get(file).is_none_or(|was| was.as_deref() != Some(level))));
        }
        Ok(Changed { files: files.into_iter().collect(), outside: Vec::new(), receipt: None })
    }

    /// Ting's test files, each with the level it declares, asked of Ting once.
    fn test_files(&self, world: &World) -> Result<Vec<TestFile>, String> {
        if let Some(files) = self.ting_files.borrow().as_ref() {
            return Ok(files.clone());
        }
        let files = world.ting.test_files().map_err(|e| format!("3:{e}"))?;
        *self.ting_files.borrow_mut() = Some(files.clone());
        Ok(files)
    }

    /// The files of `edited` (file, state before, state now) whose only edit is their declaration line (ruling 75),
    /// looking only at those Ting lists as test files declaring a level, all at once (ruling 83); with `relevel` false,
    /// not one whose level changed (`declaration_only`). Ting is not asked when nothing is edited.
    fn declaration_only(&self, world: &World, edited: Vec<(String, String, String)>, relevel: bool) -> Result<BTreeSet<String>, String> {
        Ok(self.declaration_edits(world, edited)?.into_iter().filter(|(_, moved)| relevel || !moved).map(|(file, _)| file).collect())
    }

    /// `declaration_only` with each file's whether it names another level now (`declaration_edits`).
    fn declaration_edits(&self, world: &World, edited: Vec<(String, String, String)>) -> Result<BTreeMap<String, bool>, String> {
        if edited.is_empty() {
            return Ok(BTreeMap::new());
        }
        let declared: BTreeSet<String> = self.test_files(world)?.into_iter().filter(|f| f.level.is_some()).map(|f| f.path).collect();
        let tests: Vec<(String, String, String)> = edited.into_iter().filter(|(f, _, _)| declared.contains(f)).collect();
        Ok(declaration_edits(world, &tests))
    }

    /// Ting's declarations inside the scope and its reach from every changed set in scope. Refuses a declared level
    /// `levels` does not list (ruling 36), an answer Ting says cannot be used (ruling 27), and a test file declaring a
    /// zone level that lies in no zone (ruling 56) when it is in this proof's scope: its level is one asked for, no
    /// zone is `named` (it lies in none, so a proof of one zone never refuses it), and the repository node is in scope,
    /// a change in scope reaches it, or it is new or changed.
    fn ask_ting(&mut self, world: &World, named: bool, findings: &mut Vec<String>) -> Result<(), String> {
        if self.changed.is_empty() && self.moved.is_empty() {
            return Ok(());
        }
        world.ting.check_fresh().map_err(|e| fresh_error(world.top, e))?;
        let levels = &world.config.levels;
        let top = self.tree.root().tier;
        let mut unknown = Vec::new();
        let mut unplaced = BTreeSet::new();
        for file in self.test_files(world)? {
            let zone_level = file.level.as_deref().is_some_and(|l| self.tree.tier_of(l).is_some_and(|t| t < top));
            if zone_level && self.zone_of(&file.path).is_none() {
                unplaced.insert((file.path.clone(), file.level.clone().unwrap_or_default()));
            }
            if !self.admits(&file.path, file.level.as_deref()) {
                continue;
            }
            match file.level {
                Some(level) if levels.contains(&level) => {
                    self.declared.insert(file.path, level);
                }
                Some(level) => unknown.push(format!(
                    "{} declares level {level}, which jin.toml does not list. Declare one of: {}.", file.path, levels.join(", ")
                )),
                None => {
                    self.guessed.insert(file.path);
                }
            }
        }
        if !unknown.is_empty() {
            return Err(format!("3:{}", unknown.join("\n")));
        }
        if self.changed.is_empty() {
            self.declared.clear();
            self.guessed.clear();
        }
        let sets: BTreeSet<Vec<String>> = self.changed.values().map(|c| c.files.clone()).filter(|f| !f.is_empty()).collect();
        let mut remarks = BTreeSet::new();
        for set in sets {
            let reach = world.ting.reach(&set).map_err(|e| format!("3:{e}"))?;
            crate::usable::usable(world.top, &reach, &self.left_out)?;
            remarks.extend(reach.remarks());
            self.reach.insert(set, reach);
        }
        findings.extend(remarks.into_iter().map(|remark| format!("Ting: {remark}")));
        let reached: BTreeSet<&String> = self.reach.values().flat_map(|reach| reach.tests.keys()).collect();
        let above = levels.iter().find(|l| self.tree.tier_of(l) == Some(top)).map(String::as_str);
        let refused: Vec<String> = unplaced.iter()
            .filter(|(_, level)| !named && self.zone_levels.contains(level))
            .filter(|(file, _)| self.root || reached.contains(file) || self.moved.contains(file))
            .map(|(file, level)| unzoned_test(file, level, above)).collect();
        if !refused.is_empty() {
            return Err(format!("3:{}", refused.join("\n")));
        }
        Ok(())
    }
}

/// The refusal of `file`, declaring the zone level `level` and lying in no zone (ruling 56), with its two fixes.
fn unzoned_test(file: &str, level: &str, above: Option<&str>) -> String {
    let above = above.unwrap_or("<the level above the zones>");
    format!(
        "{file} declares level {level}, a zone level, but lies in no zone, so no zone's proof would run it. Fix one of two \
         ways: add its path to the zone whose code it tests (paths = [..., {file:?}] in that [[zone]] of jin.toml), or declare \
         a level above the zones (codechi:test {above})."
    )
}

/// Whether the declared outside file `path` no longer has the bytes hashed `hash`.
fn outside_moved(world: &World, path: &str, hash: &str) -> bool {
    world.rows.current(&Row::new(OUT, path, hash)) != hash
}

/// Whether `file` is one of `paths` or lies inside one, by whole path parts; the empty path (the top) holds every
/// file. Paths are written as `cjin_cases::normal_path` writes them.
pub(crate) fn within(paths: &[String], file: &str) -> bool {
    paths.iter().any(|p| cjin_cases::path_within(p, file))
}

/// Formats a `check_fresh` error from Ting (ruling 27), pointing stale/incomplete answers at `ccting sync`.
fn fresh_error(top: &std::path::Path, error: cjin_ting::TingError) -> String {
    match error {
        cjin_ting::TingError::Other(msg) if !msg.contains("was stopped at the bound") => {
            format!("3:Ting's answer cannot be used ({msg}). Run ccting sync {}, then prove again.", top.display())
        }
        other => format!("3:{other}"),
    }
}
