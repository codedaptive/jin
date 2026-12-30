// codechi:test zut
use super::save_units;
use crate::{build_saves::BuildSaves, read_save::ReadSave};
use cjin_rows::Row;
use cjin_store::BuildReads;
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
enum Details {
    Held(String, String, Vec<Row>, BTreeMap<String, String>),
    Reads(String, String, Vec<Row>),
    Writes(String, Vec<String>),
}

#[derive(Default)]
struct Recording {
    calls: RefCell<Vec<String>>,
    details: RefCell<Vec<Details>>,
}

impl BuildSaves for Recording {
    fn save_build_reads(&mut self, _: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        self.calls.borrow_mut().push(format!("reads {unit}"));
        self.details.borrow_mut().push(Details::Reads(unit.into(), artifact.into(), rows.to_vec()));
    }

    fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row], readers: BTreeMap<String, String>) {
        self.calls.borrow_mut().push(format!("hold {unit}"));
        self.details.borrow_mut().push(Details::Held(unit.into(), artifact.into(), rows.to_vec(), readers));
    }

    fn save_build_writes(&mut self, _: &dyn BuildReads, unit: &str, files: &[String]) {
        self.calls.borrow_mut().push(format!("writes {unit}"));
        self.details.borrow_mut().push(Details::Writes(unit.into(), files.to_vec()));
    }
}

#[test]
fn save_units_saves_reads_before_writes() {
    let mut sink = Recording::default();
    let reads = [
        ReadSave::Held {
            unit: "u1".into(), artifact: "artifact1".into(),
            rows: vec![Row { kind: "wt".into(), name: "src/a.rs".into(), hash: "hash1".into() }],
            readers: [("reader1".into(), "why1".into()), ("reader2".into(), "why2".into())].into(),
        },
        ReadSave::Kept {
            unit: "u2".into(), artifact: "artifact2".into(),
            rows: vec![Row { kind: "env".into(), name: "MODE".into(), hash: "hash2".into() }],
        },
    ];
    let writes = [
        ("u1".into(), vec!["target/a.o".into(), "target/a.d".into()]),
        ("u2".into(), vec!["target/b.o".into()]),
    ];
    save_units(&mut sink, &store_memory::Memory::default(), &reads, &writes);
    assert_eq!(*sink.calls.borrow(), ["hold u1", "reads u2", "writes u1", "writes u2"]);
    assert_eq!(*sink.details.borrow(), vec![
        Details::Held("u1".into(), "artifact1".into(),
            vec![Row { kind: "wt".into(), name: "src/a.rs".into(), hash: "hash1".into() }],
            [("reader1".into(), "why1".into()), ("reader2".into(), "why2".into())].into()),
        Details::Reads("u2".into(), "artifact2".into(),
            vec![Row { kind: "env".into(), name: "MODE".into(), hash: "hash2".into() }]),
        Details::Writes("u1".into(), vec!["target/a.o".into(), "target/a.d".into()]),
        Details::Writes("u2".into(), vec!["target/b.o".into()]),
    ]);
}
