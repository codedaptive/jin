use crate::prove::{Decision, Run};
use crate::said_base::said_base;
use cjin_nodes::ROOT;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn run_nodes(&mut self, nodes: &[(String, Vec<String>)], report: &mut Report) -> Result<(), String> {
        for (id, level) in self.order.clone() {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())).cloned() else { continue };
            if self.failed_for(&id, &level).is_none() {
                let stored = self.prepare(&id, &level, &picked, report)?;
                self.prepared.insert((id, level), stored);
            }
        }
        report.size = said_base(Some(self.size(report.held)?), report.default_base.as_deref(), false);
        if let Some(size) = &report.size {
            (self.world.say)(size);
        }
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
}
