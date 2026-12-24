use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::SystemTime;

pub(super) fn made_since(
    made: &BTreeMap<PathBuf, (SystemTime, cjin_execution::Written)>, started: SystemTime,
) -> BTreeMap<PathBuf, cjin_execution::Written> {
    made.iter()
        .filter(|(_, (ended, _))| *ended >= started)
        .map(|(path, (_, written))| (path.clone(), *written))
        .collect()
}
