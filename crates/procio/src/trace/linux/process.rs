//! All of rustc's worker threads belong to the same compiled unit.
use super::tracer::Tracer;
use crate::process_reads::ProcessReads;

impl Tracer {
    /// Read the thread group once, while the thread is stopped at its first path operation.
    pub(super) fn process(&mut self, pid: i32) -> &mut ProcessReads {
        let group = *self.groups.entry(pid).or_insert_with(|| {
            let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
            let field = |key| status.lines().find_map(|l| l.strip_prefix(key)?.trim().parse::<u32>().ok());
            let group = field("Tgid:").unwrap_or(pid as u32);
            self.processes.entry(group).or_insert_with(|| ProcessReads {
                parent: field("PPid:").unwrap_or(0),
                image: std::fs::read_link(format!("/proc/{pid}/exe")).unwrap_or_default(),
                ..Default::default()
            });
            group
        });
        self.processes.entry(group).or_default()
    }
}
