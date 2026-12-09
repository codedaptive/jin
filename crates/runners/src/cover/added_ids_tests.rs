use std::collections::BTreeMap;

use ccvcslib::{PathContent, UncommittedPath};

use super::added_ids::added_ids;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8f29ae775ad8c2e48c5391";
const C: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

/// A row: its name, the uncommitted paths (`None`: ccvcslib could not answer), the unseen paths, and the map wanted,
/// or a word the error must hold (the bad path's name). Every row starts from the index `kept.txt` -> A,
/// `edited.txt` -> B.
type Row = (
    &'static str,
    Option<Vec<UncommittedPath>>,
    &'static [&'static str],
    Result<Vec<(&'static str, &'static str)>, &'static str>,
);

fn changed(path: &[u8], content: PathContent) -> UncommittedPath {
    UncommittedPath { path: path.to_vec(), content }
}

#[test]
fn added_ids_lays_the_changed_paths_over_the_index() {
    let index: BTreeMap<String, String> =
        [("kept.txt", A), ("edited.txt", B)].map(|(path, id)| (path.to_owned(), id.to_owned())).into();
    let rows: [Row; 11] = [
        ("ccvcslib could not answer: no ids", None, &[], Ok(Vec::new())),
        ("ccvcslib could not answer, a path unseen: no ids", None, &["kept.txt"], Ok(Vec::new())),
        ("nothing changed: the index ids", Some(Vec::new()), &[], Ok(vec![("edited.txt", B), ("kept.txt", A)])),
        ("an unseen path loses its index id", Some(Vec::new()), &["kept.txt"], Ok(vec![("edited.txt", B)])),
        (
            "an unseen path loses an overlaid id",
            Some(vec![changed(b"edited.txt", PathContent::Id(C.to_owned()))]),
            &["edited.txt"],
            Ok(vec![("kept.txt", A)]),
        ),
        ("an unseen path with no id", Some(Vec::new()), &["other.txt"], Ok(vec![("edited.txt", B), ("kept.txt", A)])),
        (
            "a changed tracked file takes its new id",
            Some(vec![changed(b"edited.txt", PathContent::Id(C.to_owned()))]),
            &[],
            Ok(vec![("edited.txt", C), ("kept.txt", A)]),
        ),
        (
            "an untracked file is added",
            Some(vec![changed(b"new/file.txt", PathContent::Id(C.to_owned()))]),
            &[],
            Ok(vec![("edited.txt", B), ("kept.txt", A), ("new/file.txt", C)]),
        ),
        (
            "a missing path loses its index id",
            Some(vec![changed(b"edited.txt", PathContent::Missing)]),
            &[],
            Ok(vec![("kept.txt", A)]),
        ),
        (
            "a folder loses its index id",
            Some(vec![changed(b"edited.txt", PathContent::Folder)]),
            &[],
            Ok(vec![("kept.txt", A)]),
        ),
        (
            "a path that is not UTF-8",
            Some(vec![changed(b"bad\xff", PathContent::Id(C.to_owned()))]),
            &[],
            Err("bad"),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, uncommitted, unseen, want)| {
            let unseen: Vec<String> = unseen.iter().map(|path| (*path).to_owned()).collect();
            let got = added_ids(index.clone(), uncommitted, &unseen);
            let fine = match (&got, &want) {
                (Ok(map), Ok(pairs)) => {
                    let wanted: BTreeMap<String, String> =
                        pairs.iter().map(|(path, id)| ((*path).to_owned(), (*id).to_owned())).collect();
                    *map == wanted
                }
                (Err(message), Err(word)) => message.contains(word),
                _ => false,
            };
            (!fine).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
