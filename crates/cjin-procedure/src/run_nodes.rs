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
        let size = self.size(report)?;
        (self.world.say)(&size);
        if let Some(line) = self.ask.default_base.line(&self.ask.base) {
            (self.world.say)(&line);
        }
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
}
