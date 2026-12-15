//! What one proof looks at, worked out before anything runs: the tree, the nodes the change touches and the files
//! changed in each at each level, Ting's listing and reach, and the refusals that stop the run.
use crate::declaration::declaration;
use crate::{Ask, World};
use cjin_nodes::{Node, Tree, ROOT};
use cjin_repo::FileStates;
use cjin_rows::{Row, ABSENT, OUT};
use cjin_store::Receipt;
use cjin_ting::Reach;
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

impl Changed {
    pub(crate) fn is_empty(&self) -> bool {
        self.files.is_empty() && self.outside.is_empty()
    }
}

/// The scope of one proof.
pub(crate) struct Scope {
    pub tree: Tree,
    pub states: FileStates,
    /// The zone levels and the repository levels asked for, lowest first.
    pub zone_levels: Vec<String>,
    pub repo_levels: Vec<String>,
    /// The zones visited, by id, in id order.
    pub zones: Vec<String>,
    /// Every visited node and level's changed files.
    pub changed: BTreeMap<(String, String), Changed>,
    /// Ting's test files and their declared levels.
    pub listing: BTreeMap<String, Option<String>>,
    /// Ting's reach from each distinct set of changed files.
    pub reach: BTreeMap<Vec<String>, Reach>,
}

impl Scope {
    /// The scope of `ask`, its findings added to `findings`. Err `3:` with the cause and the fix when Jin refuses: an
    /// unlisted level or zone, Ting unable to answer or its answer unusable, or an undeclared test file the change
    /// reaches, is new or is edited. Err `4:` when the repository cannot be read.
    pub(crate) fn open(world: &World, ask: &Ask, findings: &mut Vec<String>) -> Result<Scope, String> {
        let levels = &world.config.levels;
        let at = levels.iter().position(|word| *word == ask.level).ok_or_else(|| {
            let listed = if levels.is_empty() { "none".to_string() } else { levels.join(", ") };
            format!("3:{} is not one of the levels in jin.toml (levels: {listed}).", ask.level)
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
        let zones: Vec<String> = match &ask.zone {
            Some(name) => {
                let id = format!("zone:{name}");
                if tree.node(&id).is_none() {
                    let names: Vec<&str> = world.config.zones.iter().map(|z| z.name.as_str()).collect();
                    return Err(format!("3:jin.toml declares no zone {name} (zones: {}).", names.join(", ")));
                }
                vec![id]
            }
            None => tree.children(ROOT).iter().map(|zone| zone.id.clone()).collect(),
        };
        let mut scope = Scope {
            tree, states, zone_levels, repo_levels, zones: Vec::new(), changed: BTreeMap::new(),
            listing: BTreeMap::new(), reach: BTreeMap::new(),
        };
        let mut base = None;
        let mut untouched = 0;
        for id in zones {
            let mut touched = ask.full;
            for level in scope.zone_levels.clone() {
                let changed = scope.changed_at(world, ask, &id, &level, &mut base)?;
                touched |= !changed.is_empty();
                scope.changed.insert((id.clone(), level), changed);
            }
            if touched {
                scope.zones.push(id);
            } else {
                scope.changed.retain(|(node, _), _| *node != id);
                untouched += 1;
            }
        }
        for level in scope.repo_levels.clone() {
            let changed = scope.changed_at(world, ask, ROOT, &level, &mut base)?;
            scope.changed.insert((ROOT.to_string(), level), changed);
        }
        if untouched > 0 {
            findings.push(format!("{untouched} zones have no changed file and were not visited."));
        }
        let unzoned = scope.tree.unzoned().len();
        if unzoned > 0 {
            findings.push(format!("{unzoned} files lie in no zone; they belong to the repository node only."));
        }
        scope.ask_ting(world, ask, findings)?;
        Ok(scope)
    }

    /// The node with `id`.
    pub(crate) fn node(&self, id: &str) -> &Node {
        self.tree.node(id).unwrap_or_else(|| self.tree.root())
    }

    /// Whether `file` is a test file Ting lists as declaring `level` that belongs to node `id` at that level.
    pub(crate) fn owns(&self, id: &str, level: &str, file: &str) -> bool {
        self.listing.get(file).is_some_and(|l| l.as_deref() == Some(level))
            && self.tree.owner(file, level).is_ok_and(|owner| owner.id == id)
    }

    /// The code hash of the node with `id`, and its files with their states.
    pub(crate) fn code(&self, id: &str) -> (String, BTreeMap<String, String>) {
        let node = self.node(id);
        let paths = if id == ROOT { vec![String::new()] } else { node.paths.clone() };
        let files = node.files.iter().map(|f| (f.clone(), self.states.file(f).to_string())).collect();
        (self.states.code_hash(&paths), files)
    }

    /// The files of node `id` changed at `level`, against its newest receipt there or, with none, the base revision.
    fn changed_at(&self, world: &World, ask: &Ask, id: &str, level: &str, base: &mut Option<FileStates>)
        -> Result<Changed, String> {
        let (_, now) = self.code(id);
        let receipt = world.store.latest_receipt(id, level).map_err(|e| format!("4:{e}"))?;
        if let Some(receipt) = receipt {
            let outside = receipt.outside.iter()
                .filter(|(path, hash)| world.rows.current(&Row::new(OUT, path.as_str(), hash.as_str())) != **hash)
                .map(|(path, _)| path.clone()).collect();
            return Ok(Changed { files: receipt.changed(&now), outside, receipt: Some(receipt) });
        }
        if base.is_none() {
            *base = Some(world.repo.file_states_at(world.top, &ask.base).map_err(|e| format!("3:{e}"))?);
        }
        let then = base.as_ref().map(|b| &b.0).cloned().unwrap_or_default();
        let node = self.node(id);
        let inside = |file: &str| id == ROOT || node.paths.iter().any(|p| file == p || file.starts_with(&format!("{p}/")));
        let mut files: BTreeSet<String> = now.iter().filter(|(f, s)| then.get(*f) != Some(*s)).map(|(f, _)| f.clone()).collect();
        files.extend(then.keys().filter(|f| inside(f) && !now.contains_key(*f)).cloned());
        Ok(Changed { files: files.into_iter().collect(), outside: Vec::new(), receipt: None })
    }

    /// Ting's listing and its reach from every visited node's changed files. Refuses when Ting cannot answer, when
    /// its answer cannot be used, or when an undeclared test file is reached, new or edited.
    fn ask_ting(&mut self, world: &World, ask: &Ask, findings: &mut Vec<String>) -> Result<(), String> {
        if self.changed.is_empty() {
            return Ok(());
        }
        let listed = world.ting.test_files().map_err(|e| format!("3:{e}"))?;
        self.listing = listed.into_iter().map(|file| (file.path, file.level)).collect();
        let mut stops = BTreeSet::new();
        let mut remarks = BTreeSet::new();
        let sets: BTreeSet<Vec<String>> = self.changed.values().map(|c| c.files.clone()).filter(|f| !f.is_empty()).collect();
        for set in sets {
            let reach = world.ting.reach(&set).map_err(|e| format!("3:{e}"))?;
            stops.extend(reach.stops());
            remarks.extend(reach.remarks());
            self.reach.insert(set, reach);
        }
        if !stops.is_empty() {
            let reasons = stops.into_iter().collect::<Vec<_>>().join("; ");
            return Err(format!(
                "3:Ting's answer cannot be used ({reasons}). Run ccting sync {}, then prove again.",
                world.top.display()
            ));
        }
        findings.extend(remarks.into_iter().map(|remark| format!("Ting: {remark}")));
        let mut met = BTreeSet::new();
        for (changed, reach) in self.changed.values().filter_map(|c| self.reach.get(&c.files).map(|r| (c, r))) {
            met.extend(reach.tests.keys().cloned());
            met.extend(changed.files.iter().filter(|f| self.listing.contains_key(*f)).cloned());
        }
        if ask.full {
            met.extend(self.listing.keys().filter(|f| self.zones.iter().any(|z| self.node(z).holds(f))).cloned());
        }
        let undeclared: Vec<&String> = self.listing.iter().filter(|(_, level)| level.is_none()).map(|(f, _)| f).collect();
        let refused: Vec<String> = undeclared.iter().filter(|f| met.contains(**f)).map(|f| declaration(f, &world.config.levels)).collect();
        if !refused.is_empty() {
            return Err(format!("3:{}", refused.join("\n")));
        }
        if !undeclared.is_empty() {
            findings.push(format!("{} test files declare no level; the change does not reach them.", undeclared.len()));
        }
        Ok(())
    }
}
