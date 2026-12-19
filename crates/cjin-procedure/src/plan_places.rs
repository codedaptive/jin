use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn place_kept(&self, report: &mut Report) -> Result<(), String> {
        for runner in &self.world.config.runners {
            for root in &runner.roots {
                let source = format!("{}:{}", runner.name, root.path);
                let Some(inv) = cjin_discovery::matching_inventory(
                    self.world.store, &source, &|row| self.world.rows.current(row),
                ).map_err(|e| format!("4:{e}"))? else {
                    continue;
                };
                let mut ids = inv.tests;
                if self.ask.include_ignored {
                    ids.extend(inv.ignored);
                }
                if ids.is_empty() {
                    continue;
                }
                let unknown = self.world.runners.runner(&runner.kind).plan_places(runner, &root.path, &ids);
                if unknown.is_empty() {
                    continue;
                }
                let names = unknown[..unknown.len().min(3)].join(", ");
                let more = if unknown.len() > 3 { format!(" and {} more", unknown.len() - 3) } else { String::new() };
                report.planned.push(format!(
                    "{source}: not yet known: {names}{more}; prove decides once it has listed them whether the run goes wide."
                ));
            }
        }
        Ok(())
    }
}
