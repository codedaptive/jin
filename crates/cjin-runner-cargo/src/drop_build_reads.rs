use crate::{call_store::CallStore, read_save::ReadSave};

impl CallStore<'_> {
    pub(crate) fn drop_build_reads(&self, batch: Vec<ReadSave>) {
        let mut reads = self.reads.lock().unwrap_or_else(|e| e.into_inner());
        let mut readers = self.readers.lock().unwrap_or_else(|e| e.into_inner());
        for read in batch {
            let (ReadSave::Kept { unit, artifact, .. } | ReadSave::Held { unit, artifact, .. }) = read;
            let key = (unit, artifact);
            reads.remove(&key);
            readers.remove(&key);
        }
    }
}

#[cfg(test)]
#[path = "drop_build_reads_tests.rs"]
mod tests;
