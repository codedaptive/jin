use std::cell::Cell;
use std::collections::BTreeMap;

use ccvcslib::RevisionEntryKind::{self, ExecutableFile, File, Link, NestedRepository};

use super::wanted_entries::wanted_entries;

type Wanted = Result<Vec<(String, RevisionEntryKind, String)>, String>;

/// One case: the left-out entries, what `ids` gives, the answer, and whether `ids` is called.
struct Row {
    case: &'static str,
    left_out: &'static [(&'static str, RevisionEntryKind)],
    ids: Result<&'static [(&'static str, &'static str)], &'static str>,
    wanted: Wanted,
    ids_called: bool,
}

fn owned(rows: &[(&str, RevisionEntryKind, &str)]) -> Wanted {
    Ok(rows.iter().map(|(path, kind, id)| (path.to_string(), *kind, id.to_string())).collect())
}

#[test]
fn wanted_entries_reads_every_left_out_file_by_its_index_id() {
    let ids: &[(&str, &str)] = &[("a.txt", "1111"), ("bin/run", "2222"), ("link", "3333"), ("unused", "4444")];
    let rows = [
        Row {
            case: "files and nested repositories mixed",
            left_out: &[("link", Link), ("sub", NestedRepository), ("a.txt", File), ("bin/run", ExecutableFile)],
            ids: Ok(ids),
            wanted: owned(&[("link", Link, "3333"), ("a.txt", File, "1111"), ("bin/run", ExecutableFile, "2222")]),
            ids_called: true,
        },
        Row {
            case: "only nested repositories",
            left_out: &[("sub", NestedRepository), ("deps/x", NestedRepository)],
            ids: Ok(ids),
            wanted: Ok(Vec::new()),
            ids_called: false,
        },
        Row { case: "empty left_out", left_out: &[], ids: Ok(ids), wanted: Ok(Vec::new()), ids_called: false },
        Row {
            case: "a path with no id",
            left_out: &[("a.txt", File), ("gone.txt", File)],
            ids: Ok(ids),
            wanted: Err("the index holds no entry for gone.txt".to_string()),
            ids_called: true,
        },
        Row {
            case: "ids fails",
            left_out: &[("a.txt", File)],
            ids: Err("git ls-files failed: boom"),
            wanted: Err("git ls-files failed: boom".to_string()),
            ids_called: true,
        },
    ];
    for row in rows {
        let called = Cell::new(false);
        let left_out: Vec<(String, RevisionEntryKind)> =
            row.left_out.iter().map(|(path, kind)| (path.to_string(), *kind)).collect();
        let got = wanted_entries(&left_out, || {
            called.set(true);
            row.ids
                .map(|ids| ids.iter().map(|(path, id)| (path.to_string(), id.to_string())).collect::<BTreeMap<_, _>>())
                .map_err(str::to_string)
        });
        assert_eq!(got, row.wanted, "{}", row.case);
        assert_eq!(called.get(), row.ids_called, "{}: ids called", row.case);
    }
}
