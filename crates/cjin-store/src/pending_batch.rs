use crate::pending_result::PendingResult;
use crate::run_end_ms::run_end_ms;
use crate::{FileTime, PendingBuilds, SavedRun, UnsettledRun};

pub struct PendingBatch {
    pub id: String,
    pub ids: Vec<String>,
    pub builds: PendingBuilds,
    pub ended_ms: i64,
    pub build: Option<String>,
    pub runner: String,
    pub root: String,
    pub tools: Vec<(String, String)>,
    pub replaced: Vec<(String, Vec<String>)>,
    pub kept: Vec<String>,
    results: Vec<PendingResult>,
    files: Vec<(String, String, i64)>,
}

impl PendingBatch {
    pub(crate) fn of(batch: UnsettledRun<'_>, id: String, ids: Vec<String>, build: Option<&str>) -> PendingBatch {
        PendingBatch {
            id,
            ids,
            builds: PendingBuilds::of(batch.ended_at, batch.build_reads, batch.build_writes),
            ended_ms: run_end_ms(batch.ended_at),
            build: build.map(Into::into),
            runner: batch.runner.into(),
            root: batch.root.into(),
            tools: batch.tools.to_vec(),
            replaced: batch.replaced.to_vec(),
            kept: batch.kept.to_vec(),
            results: batch.runs.iter().map(PendingResult::of).collect(),
            files: batch.files.iter().map(|file| (file.source.into(), file.file.into(), file.duration_ms)).collect(),
        }
    }

    pub fn runs(&self) -> Vec<SavedRun<'_>> {
        self.results.iter().map(PendingResult::run).collect()
    }

    pub fn files(&self) -> Vec<FileTime<'_>> {
        self.files.iter().map(|(source, file, duration_ms)| FileTime { source, file, duration_ms: *duration_ms }).collect()
    }
}

#[cfg(test)]
#[path = "pending_batch_tests.rs"]
mod tests;
