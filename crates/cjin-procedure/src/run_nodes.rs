use crate::prove::{Decision, Run};
use cjin_nodes::ROOT;
use cjin_report::Report;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn run_nodes(&mut self, nodes: &[(String, Vec<String>)], report: &mut Report) -> Result<(), String> {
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
        let mut climbed = BTreeMap::new();
        for (id, levels) in self.changed_first(nodes).iter().filter(|(id, _)| id != ROOT) {
            climbed.insert(id.clone(), self.climb(id, levels, Vec::new(), report)?);
        }
        for (id, _) in nodes.iter().filter(|(id, _)| id != ROOT) {
            match climbed.remove(id) {
                Some(Ok(top)) => tops.extend(top),
                Some(Err(why)) => blocked.push(why),
                None => {}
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
}
