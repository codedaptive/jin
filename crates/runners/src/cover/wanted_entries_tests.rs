use std::collections::BTreeMap;

use ccvcslib::RevisionEntryKind::{self, ExecutableFile, File, Link, NestedRepository};

use super::wanted_entries::wanted_entries;

type Wanted = Result<Vec<(String, RevisionEntryKind, String)>, String>;

/// One case: its name, the left-out entries, and the answer.
type Row = (&'static str, &'static [(&'static str, RevisionEntryKind)], Wanted);

fn owned(rows: &[(&str, RevisionEntryKind, &str)]) -> Wanted {
    Ok(rows.iter().map(|(path, kind, id)| (path.to_string(), *kind, id.to_string())).collect())
}

#[test]
fn wanted_entries_reads_every_left_out_file_by_its_index_id() {
    let ids: BTreeMap<String, String> = [("a.txt", "1111"), ("bin/run", "2222"), ("link", "3333"), ("unused", "4444")]
        .iter()
        .map(|(path, id)| (path.to_string(), id.to_string()))
        .collect();
    let rows: [Row; 4] = [
        (
            "files and nested repositories mixed",
            &[("link", Link), ("sub", NestedRepository), ("a.txt", File), ("bin/run", ExecutableFile)],
            owned(&[("link", Link, "3333"), ("a.txt", File, "1111"), ("bin/run", ExecutableFile, "2222")]),
        ),
        ("only nested repositories", &[("sub", NestedRepository), ("deps/x", NestedRepository)], Ok(Vec::new())),
        ("empty left_out", &[], Ok(Vec::new())),
        (
            "a path with no id",
            &[("a.txt", File), ("gone.txt", File)],
            Err("the index holds no entry for gone.txt".to_string()),
        ),
    ];
    for (case, left_out, wanted) in rows {
        let left_out: Vec<(String, RevisionEntryKind)> =
            left_out.iter().map(|(path, kind)| (path.to_string(), *kind)).collect();
        assert_eq!(wanted_entries(&left_out, &ids), wanted, "{case}");
    }
}
