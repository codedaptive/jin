use crate::listed_in::listed_in;
use crate::prove::Run;
use crate::scope::Changed;
use crate::select::{select, Selection};
use crate::unheld_picks::unheld_picks;
use cjin_report::Report;
use cjin_store::Receipt;

impl Run<'_> {
    pub(crate) fn partial_picks(&self, id: &str, level: &str, changed: &Changed, receipt: &Receipt, report: &mut Report)
        -> Result<Option<Selection>, String> {
        let mut picked = select(self.world, &self.scope, id, level, changed, None, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        picked.held = receipt.tests.iter().map(|test| (test.test.clone(), test.clone())).collect();
        let is_test = |file: &str| crate::test_pick::test_pick(&self.scope, file);
        let unheld = unheld_picks(&picked, is_test, |file| listed_in(self.world, file))?;
        let Some(first) = unheld.first() else { return Ok(None) };
        picked.ids.retain(|test, _| !picked.held.contains_key(test));
        for files in [&mut picked.files, &mut picked.uncertain] {
            files.retain(|file, _| !is_test(file) || unheld.contains(file));
        }
        let more = if unheld.len() > 1 { format!(" and {} more", unheld.len() - 1) } else { String::new() };
        report.findings.push(format!(
            "{id} {level}: receipt {} holds only the tests it holds; {first}{more} it does not hold is new, changed or reached, so it runs.",
            &receipt.id()[..12]
        ));
        report.held += receipt.tests.len();
        Ok(Some(picked))
    }
}
