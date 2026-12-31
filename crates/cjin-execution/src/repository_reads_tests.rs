// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl cjin_rows::RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> cjin_rows::Row { cjin_rows::Row::new(kind, name, "hash") }
    fn current(&self, row: &cjin_rows::Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<cjin_rows::Row> { vec![] }
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        failed_reads: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> cjin_rows::ReadRows {
        cjin_rows::ReadRows {
            rows: reads.iter().map(|path| cjin_rows::Row::new(
                cjin_rows::WT, path.to_string_lossy(),
                if failed_reads.contains(path) { cjin_rows::UNREADABLE } else { "read-hash" },
            )).collect(),
            untracked: vec![], outputs: BTreeSet::new(),
        }
    }
    fn changed_since(&self, _: &[cjin_rows::Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn repository_reads_excludes_programs_while_read_rows_keeps_them() {
    let tracer = tracer_fake::Fake::new([]);
    let ctx = crate::Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source,
        state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let mixed = cjin_tracer::Traced {
        reads: BTreeSet::from([PathBuf::from("/repo/nul/data"), PathBuf::from("/repo/test.py")]),
        unresolved: BTreeSet::from([PathBuf::from("/repo/nul/data")]),
        ..Default::default()
    };
    assert_eq!(
        ctx.repository_reads(&mixed).rows,
        [
            cjin_rows::Row::new(cjin_rows::WT, "/repo/nul/data", cjin_rows::UNREADABLE),
            cjin_rows::Row::new(cjin_rows::WT, "/repo/test.py", "read-hash"),
        ],
    );
    for (label, reads, expected) in [
        ("repository read and program", BTreeSet::from([PathBuf::from("/repo/test.py")]),
            vec![cjin_rows::Row::new(cjin_rows::WT, "/repo/test.py", "read-hash")]),
        ("program only", BTreeSet::new(), vec![]),
    ] {
        let run = cjin_tracer::Traced {
            reads, programs: BTreeMap::from([(PathBuf::from("/tools/python3"), "hash".into())]),
            ..Default::default()
        };
        assert_eq!(ctx.repository_reads(&run).rows, expected, "{label}");
        let mut with_program = expected;
        with_program.push(cjin_rows::Row::new(cjin_rows::PROGRAM, "/tools/python3", "hash+x"));
        assert_eq!(ctx.read_rows(&run).rows, with_program, "{label}");
    }
}
