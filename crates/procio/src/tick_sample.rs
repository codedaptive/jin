use std::time::{Duration, Instant};

use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::output_len::output_len;
use crate::process_row::ProcessRow;
use crate::run_spec::RunSpec;
use crate::sample_tree_cpu::sample_tree_cpu;
use crate::stop_cause::StopCause;
use crate::tick::Tick;

impl Tick {
    pub(crate) fn sample(
        &mut self,
        spec: &RunSpec,
        program: &str,
        root: u32,
        rows: Option<Vec<ProcessRow>>,
        read_from: Duration,
        start: Instant,
    ) -> (Option<StopCause>, Duration) {
        let elapsed = start.elapsed();
        let told = self.told.due(|| crate::term_tree::term_tree(root, rows.as_deref()));
        let tree_cpu = rows.map(|rows| sample_tree_cpu(&mut self.ledger, &rows, root));
        self.table_read |= tree_cpu.is_some();
        let output_len = output_len(spec, &mut self.lens);
        if spec.pass_through {
            self.copied = copy_log_to_stderr(&spec.log, self.copied);
            self.copied_err = spec.stderr_log.as_deref().map_or(0, |path| copy_log_to_stderr(path, self.copied_err));
        }
        let cause = StopCause::now(spec, &mut self.watch, read_from..elapsed, output_len, tree_cpu, told);
        if cause.is_none() {
            self.alive(spec, program, elapsed, |_| output_len);
        }
        (cause, elapsed)
    }
}
