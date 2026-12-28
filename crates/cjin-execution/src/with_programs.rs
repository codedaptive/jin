use crate::Execution;

impl Execution<'_> {
    pub fn with_programs(&self, run: &cjin_tracer::Traced, mut read: cjin_rows::ReadRows) -> cjin_rows::ReadRows {
        for (path, hash) in &run.programs {
            if self.evaluator.is_output(path, &run.created, self.tracked) {
                continue;
            }
            read.rows.push(cjin_rows::Row::new(cjin_rows::PROGRAM, path.to_string_lossy(), format!("{hash}+x")));
        }
        read
    }
}
