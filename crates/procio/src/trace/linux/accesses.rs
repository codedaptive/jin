//! Keep failed opens as reads. Only the exit stop can confirm a write.
use super::{get_regs::{get_regs, HOST}, read_kind_of::read_kind_of, record_call::record_call,
    traced_call_of::traced_call_of, tracee_unseen::tracee_unseen, tracer::Tracer};
use crate::{ReadKind, UnseenWhy};
use std::path::PathBuf;

impl Tracer {
    pub(super) fn on_entry(&mut self, pid: i32) {
        let seen = get_regs(pid).and_then(|regs| {
            let Some((regs, _)) = regs else { return Ok(()) };
            let Some(call) = traced_call_of(HOST, &regs) else { return Ok(()) };
            if let Some((path, unresolved)) = record_call(pid, call)? {
                let mut kind = read_kind_of(pid, HOST, &regs, &path)?;
                if kind >= ReadKind::Write {
                    self.pending.insert(pid, (path.clone(), kind));
                    kind = ReadKind::Open;
                }
                if unresolved {
                    self.unresolved.insert(path.clone());
                    self.process(pid).unresolved.insert(path.clone());
                }
                self.access(pid, path, kind);
            }
            Ok(())
        });
        if let Err(why) = seen {
            self.lost(pid, why);
        }
    }

    pub(super) fn on_exit(&mut self, pid: i32) {
        let Some((path, kind)) = self.pending.remove(&pid) else { return };
        match get_regs(pid) {
            Ok(Some((_, result))) if result >= 0 => self.access(pid, path, kind),
            Err(why) => self.lost(pid, why),
            _ => {}
        }
    }

    fn access(&mut self, pid: i32, path: PathBuf, kind: ReadKind) {
        self.kinds.entry(path.clone()).and_modify(|k| *k = (*k).max(kind)).or_insert(kind);
        self.process(pid).paths.entry(path.clone()).and_modify(|k| *k = (*k).max(kind)).or_insert(kind);
        if self.named_reads && pid != self.root && self.groups.get(&pid) == Some(&(self.root as u32)) {
            if let Ok(name) = std::fs::read_to_string(format!("/proc/{pid}/comm")) {
                self.process(pid).named.entry(name.trim_end().into()).or_default().insert(path.clone());
            }
        }
        self.read.insert(path);
    }

    fn lost(&mut self, pid: i32, why: UnseenWhy) {
        let found = tracee_unseen(pid, why);
        if !self.unseen.contains(&found) {
            self.unseen.push(found);
        }
    }
}
