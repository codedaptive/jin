use crate::prove::{Decision, Run};
use cjin_nodes::ROOT;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn run_nodes(&mut self, nodes: &[(String, Vec<String>)], report: &mut Report) -> Result<(), cjin_runner::RunFault> {
        for (id, level) in self.order.clone() {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())).cloned() else { continue };
            let key = (id, level);
            if !self.prepared.contains_key(&key) {
                match self.prepare(&key.0, &key.1, &picked, report) {
                    Ok(stored) => {
                        self.prepared.insert(key, stored);
                    }
                    Err(error) => {
                        self.report_prepared(report);
                        return Err(error);
                    }
                }
            }
        }
        self.share_zone_runs();
        let size = self.size(report)?;
        (self.world.say)(&size);
        if let Some(line) = self.ask.default_base.line(&self.ask.base) {
            (self.world.say)(&line);
        }
        report.size = Some(size);
        let mut tops = Vec::new();
        let mut blocked = Vec::new();
        for (id, levels) in self.ordered_zones(nodes) {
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

    fn ordered_zones<'a>(&self, nodes: &'a [(String, Vec<String>)]) -> Vec<&'a (String, Vec<String>)> {
        let changed = self.scope.zones_of(&self.scope.moved.iter().cloned().collect::<Vec<_>>());
        let mut positions = std::collections::BTreeMap::new();
        let mut shared_changed = false;
        for (position, zone) in self.world.config.zones.iter().enumerate() {
            let id = format!("zone:{}", zone.name);
            shared_changed |= zone.shared && changed.contains(&id);
            positions.insert(id, position);
        }
        let mut zones: Vec<_> = nodes.iter().filter(|(id, _)| id != ROOT).collect();
        zones.sort_by_cached_key(|(id, _)| {
            (!shared_changed && !changed.contains(id), positions.get(id).copied().unwrap_or(positions.len()))
        });
        zones
    }

    fn share_zone_runs(&mut self) {
        let Some(level) = self.scope.repo_levels.first() else { return };
        let key = (ROOT.to_string(), level.clone());
        let Some(mut root) = self.prepared.remove(&key) else { return };
        let wide = self.undeclared_cases();
        let mut shared = std::collections::BTreeSet::new();
        for ((node, _), zone) in &mut self.prepared {
            if node == ROOT { continue; }
            for (case, _) in &zone.to_run {
                let Some(file) = wide.get(&case.id) else { continue };
                if !self.scope.runs_undeclared(ROOT, level, file) { continue; }
                shared.insert(case.id.clone());
                if let Some(claims) = root.claims.get(&case.id).cloned() {
                    zone.claims.entry(case.id.clone()).or_default().extend(claims);
                }
            }
        }
        let queued = root.to_run.into_iter().zip(root.estimates);
        (root.to_run, root.estimates) = queued.filter(|((case, _), _)| !shared.contains(&case.id)).unzip();
        self.prepared.insert(key, root);
    }
}
