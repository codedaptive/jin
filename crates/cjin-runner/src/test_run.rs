use cjin_rows::{Reason, Row};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestRun {
    pub leftovers: Vec<String>,
    pub input_gap: usize,
    pub outcome: String,
    pub reason: Option<Reason>,
    pub fault: Option<crate::MetFault>,
    pub why: String,
    pub output: String,
    pub duration_ms: Option<i64>,
    pub file_duration_ms: Option<i64>,
    pub rows: Vec<Row>,
    pub group: Option<(String, String, Vec<Row>)>,
    pub untracked: Vec<String>,
    pub started: std::time::SystemTime,
    pub started_monotonic: std::time::Instant,
    pub ended_at: std::time::SystemTime,
    pub ended_monotonic: std::time::Instant,
    pub evidence: cjin_rows::RunEvidence,
    pub build_records: crate::BuildRecords,
}

impl TestRun {
    pub fn gap<'a>(&self, cases: impl IntoIterator<Item = &'a mut std::collections::BTreeSet<String>>) -> usize {
        let registered: std::collections::BTreeSet<_> = self.rows.iter()
            .filter(|r| matches!(r.kind.as_str(), cjin_rows::WT | cjin_rows::LIST | cjin_rows::STAT))
            .map(|r| r.name.as_str()).collect();
        let mut union = std::collections::BTreeSet::new();
        let mut least = usize::MAX;
        for paths in cases {
            paths.retain(|p| registered.contains(p.as_str()));
            least = least.min(paths.len());
            union.extend(paths.iter().cloned());
        }
        union.len().saturating_sub(least)
    }
}
