use crate::Execution;

impl Execution<'_> {
    pub fn repository_reads(&self, run: &cjin_tracer::Traced) -> cjin_rows::ReadRows {
        self.evaluator.rows_from_reads(&run.reads, &run.kinds, &run.unresolved, self.tracked, &run.created)
    }
}

#[cfg(test)]
#[path = "repository_reads_tests.rs"]
mod tests;
