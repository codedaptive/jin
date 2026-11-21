//! RunScratch: the folder one run writes outside the repository, holding its log and the runner's scratch.
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// A folder under the system's temporary folder that this value made, named by the process id, the time and a
/// counter so no two runs share one. It sits outside every check's cover, as the runners crate needs of the log and
/// the scratch. Dropping it removes that folder and nothing else; the log's bytes are read back before then, and the
/// store keeps them.
pub(crate) struct RunScratch {
    pub(super) folder: PathBuf,
    /// Where the run's whole output is logged; not made until the run starts.
    pub log: PathBuf,
    /// The runner's scratch folder, made empty.
    pub scratch: PathBuf,
}

impl RunScratch {
    /// Makes the folder and its empty scratch folder; a folder already there of that name is an error, never reused.
    pub(crate) fn new() -> io::Result<RunScratch> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
        let folder = std::env::temp_dir().join(format!(
            "tensile-run-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&folder)?;
        let scratch = RunScratch { log: folder.join("run.log"), scratch: folder.join("scratch"), folder };
        fs::create_dir(&scratch.scratch)?;
        Ok(scratch)
    }
}
