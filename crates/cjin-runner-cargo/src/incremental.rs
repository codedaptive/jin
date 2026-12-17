//! Verified Cargo incremental session tracking under `<target>/debug/incremental`.
//! Rustc reads prior session files (`s-<ts>-<id>-<hash>/...`) and writes a new `s-<ts>-<id>-working/`
//! directory, renaming it to `s-<ts>-<id>-<final>` on exit. We only trust a prior session whose recorded
//! build reads exist in Jin's store and whose un-re-read rows are still current; otherwise we remove the
//! incremental directory and rebuild clean.
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Component, Path};

/// Incremental cache directories read and written by one compiled unit during a traced build.
#[derive(Default)]
pub(super) struct IncrTrace {
    written_prefixes: BTreeSet<(String, String)>,
    touched_sessions: BTreeSet<(String, String)>,
}

impl IncrTrace {
    /// Classifies `file` under `incremental_root` (`<target>/debug/incremental`), returning `true` when it
    /// is an expected rustc incremental cache path and recording any read or written session.
    pub(super) fn classify(&mut self, incremental_root: &Path, file: &Path, kind: &'static str) -> bool {
        let Ok(rel) = file.strip_prefix(incremental_root) else { return false };
        let parts: Vec<&str> = rel.components().filter_map(|c| match c {
            Component::Normal(s) => s.to_str(),
            _ => None,
        }).collect();
        match parts.as_slice() {
            [] | [_] => true,
            [dir, entry, rest @ ..] => {
                if entry.ends_with(".lock") {
                    return true;
                }
                if let Some(prefix) = entry.strip_suffix("-working") {
                    self.written_prefixes.insert(((*dir).to_string(), prefix.to_string()));
                    return true;
                }
                if entry.starts_with("s-") {
                    if !rest.is_empty() && kind == cjin_rows::WT {
                        self.touched_sessions.insert(((*dir).to_string(), (*entry).to_string()));
                    }
                    return true;
                }
                false
            }
        }
    }

    /// Prior incremental sessions whose files this unit read (excluding its own newly finalized session).
    pub(super) fn read_sessions(&self) -> Vec<(String, String)> {
        self.touched_sessions.iter()
            .filter(|(dir, session)| !self.written_prefixes.iter().any(|(d, p)| d == dir && session.starts_with(&format!("{p}-"))))
            .cloned()
            .collect()
    }

    /// Finalized session directories on disk produced by this compilation.
    pub(super) fn written_sessions(&self, incremental_root: &Path) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (dir, prefix) in &self.written_prefixes {
            let want = format!("{prefix}-");
            let Ok(entries) = std::fs::read_dir(incremental_root.join(dir)) else { continue };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(name) = name.to_str() else { continue };
                if name.starts_with(&want) && !name.ends_with("-working") && entry.path().is_dir() {
                    out.push((dir.clone(), name.to_string()));
                }
            }
        }
        out
    }

    /// All `<unit_dir>` names touched by this unit under `debug/incremental`.
    pub(super) fn touched_dirs(&self) -> BTreeSet<String> {
        self.written_prefixes.iter().chain(&self.touched_sessions).map(|(d, _)| d.clone()).collect()
    }

    /// Store key for an incremental session belonging to compilation `message` in `unit_dir`.
    pub(super) fn session_key(message: &Value, unit_dir: &str) -> String {
        format!("{}incr:{unit_dir}:{}", cjin_store::CARGO_EVIDENCE, super::compilation::key(message))
    }

    /// Removes each named unit directory under `incremental_root` before a clean retry.
    pub(super) fn remove_dirs(incremental_root: &Path, dirs: &BTreeSet<String>) {
        for dir in dirs {
            let _ = std::fs::remove_dir_all(incremental_root.join(dir));
        }
    }

    /// Checks every prior incremental session read by rebuilt units: its stored rows must exist and any row not
    /// re-read in this build must still match the working tree; valid un-re-read rows are merged into the unit.
    pub(super) fn verify_all(units: &[super::compilation::Compilation], edges: &[BTreeSet<usize>],
        inputs_by_unit: &mut [Vec<cjin_rows::Row>], incr: &[Self], store: &dyn cjin_store::BuildReads,
        evaluator: &dyn cjin_rows::RowSource, missing: &mut BTreeSet<String>) -> Result<BTreeSet<String>, String> {
        let mut bad = BTreeSet::new();
        for (index, unit) in units.iter().enumerate() {
            let prior_sessions = incr[index].read_sessions();
            if unit.fresh || prior_sessions.is_empty() { continue; }
            let covered: BTreeSet<String> = super::build_files::combined(index, edges, inputs_by_unit).into_iter().map(|r| r.name).collect();
            let mut extra = Vec::new();
            let mut ok = true;
            for (unit_dir, session) in prior_sessions {
                let key = Self::session_key(&unit.message, &unit_dir);
                let Some(rows) = store.build_reads(&key, &session)?.filter(|r| !r.is_empty()) else {
                    bad.insert(unit_dir); ok = false; continue;
                };
                for r in rows {
                    if !covered.contains(&r.name) {
                        if evaluator.current(&r) != r.hash { bad.insert(unit_dir); ok = false; break; }
                        extra.push(r);
                    }
                }
            }
            if ok { inputs_by_unit[index].extend(extra); } else { missing.insert(unit.package.clone()); }
        }
        Ok(bad)
    }
}

#[cfg(test)]
mod tests {
    use super::IncrTrace;
    use cjin_rows::{LIST, STAT, WT};

    #[test]
    fn classifies_prior_and_written_incremental_sessions() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("debug/incremental");
        let unit = root.join("search-abc");
        let mut trace = IncrTrace::default();
        assert!(trace.classify(&root, &root, LIST));
        assert!(trace.classify(&root, &unit, STAT));
        assert!(trace.classify(&root, &unit.join("s-2-def.lock"), WT));
        assert!(trace.classify(&root, &unit.join("s-1-abc-old/dep-graph.bin"), WT));
        assert!(trace.classify(&root, &unit.join("s-2-def-working/query-cache.bin"), WT));
        assert!(trace.classify(&root, &unit.join("s-2-def-final/work-products.bin"), WT));
        assert!(!trace.classify(&root, &unit.join("unexpected.bin"), WT));
        assert_eq!(trace.read_sessions(), vec![("search-abc".into(), "s-1-abc-old".into())]);
        std::fs::create_dir_all(unit.join("s-2-def-final")).unwrap();
        assert_eq!(trace.written_sessions(&root), vec![("search-abc".into(), "s-2-def-final".into())]);
    }
}
