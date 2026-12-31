use super::{change::Change, get_regs::{get_regs, HOST}, read_kind_of::read_kind_of, record_call::record_call,
    recorded::Recorded, traced_call::RenameEffect, traced_call_of::traced_call_of,
    tracee_unseen::tracee_unseen, tracer::Tracer};
use crate::{ReadKind, UnseenWhy};
use std::path::PathBuf;

impl Tracer {
    pub(super) fn on_entry(&mut self, pid: i32) {
        let seen = get_regs(pid).and_then(|regs| {
            let Some((regs, _)) = regs else { return Ok(()) };
            let Some(call) = traced_call_of(HOST, &regs) else { return Ok(()) };
            match record_call(pid, call)? {
                Some(Recorded::Read(path, unresolved)) => {
                    let mut kind = read_kind_of(pid, HOST, &regs, &path)?;
                    if kind >= ReadKind::Write {
                        self.pending.insert(pid, Change::Write(path.clone(), kind));
                        kind = ReadKind::Open;
                    }
                    if unresolved {
                        self.unresolved.insert(path.clone());
                        self.process(pid).unresolved.insert(path.clone());
                    }
                    self.access(pid, path, kind);
                }
                Some(Recorded::Change(change)) => {
                    self.pending.insert(pid, change);
                }
                None => {}
            }
            Ok(())
        });
        if let Err(why) = seen {
            self.lost(pid, why);
        }
    }

    pub(super) fn on_exit(&mut self, pid: i32) {
        let Some(change) = self.pending.remove(&pid) else { return };
        match get_regs(pid) {
            Ok(Some((_, result))) if result >= 0 => self.commit(pid, change),
            Err(why) => self.lost(pid, why),
            _ => {}
        }
    }

    fn commit(&mut self, pid: i32, change: Change) {
        match change {
            Change::Write(path, kind) => self.access(pid, path, kind),
            Change::Remove { path, unresolved } => {
                if unresolved {
                    self.process(pid).unresolved_removed.insert(path.clone());
                }
                self.process(pid).removed.insert(path);
            }
            Change::Rename { from, to, unresolved_from, unresolved_to, effect } => {
                let exchange = effect == RenameEffect::Exchange;
                let process = self.process(pid);
                if unresolved_from {
                    process.unresolved_rename_from.insert(from.clone());
                    if exchange {
                        process.unresolved_rename_to.insert(from.clone());
                    }
                }
                if unresolved_to {
                    process.unresolved_rename_to.insert(to.clone());
                    if exchange {
                        process.unresolved_rename_from.insert(to.clone());
                    }
                }
                match effect {
                    RenameEffect::Ordinary => {}
                    RenameEffect::Exchange => {
                        self.process(pid).renamed.insert(from.clone(), to.clone());
                    }
                    RenameEffect::Whiteout => {
                        if unresolved_from {
                            self.unresolved.insert(from.clone());
                            self.process(pid).unresolved.insert(from.clone());
                        }
                        self.access(pid, from.clone(), ReadKind::Create);
                    }
                }
                self.process(pid).renamed.insert(to, from);
            }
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

#[cfg(test)]
#[path = "accesses_tests.rs"]
mod tests;
