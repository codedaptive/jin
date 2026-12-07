use std::cell::RefCell;
use std::collections::BTreeMap;

use ccvcslib::{RevisionEntry, RevisionEntryKind as Kind};

use super::tree_ids::tree_ids;
use super::EntriesError;
use crate::{CoverEntry, EntryContent};

const HELLO: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const ABC: &str = "f2ba8f84ab5c1bce84a7b441cb1959cfc7093b7f";
const LINK: &str = "link-blob";
const LINK_OTHER: &str = "other-link-blob";
const SUB: &str = "sub-commit";

type Row = (&'static str, Vec<RevisionEntry>, Result<Vec<CoverEntry>, EntriesError>, Vec<Vec<String>>, Option<&'static str>);

#[test]
fn tree_ids_selects_entries_reads_links_and_preserves_file_digests() {
    let rev = |kind, id: &str, path: &str| RevisionEntry::new(kind, id, path);
    let file = |path: &str, executable, id: &str| CoverEntry {
        path: path.into(), content: EntryContent::file_with_id(executable, Vec::new(), id.into()),
    };
    let link = |path: &str, target: &str| CoverEntry { path: path.into(), content: EntryContent::Link { target: target.into() } };
    let many: Vec<String> = (0..65).map(|n| format!("link-{n:02}")).collect();
    let rows: Vec<Row> = vec![
        (
            "mixed tree, duplicate link id",
            vec![rev(Kind::File, HELLO, "src/z"), rev(Kind::Link, LINK, "src/link2"),
                 rev(Kind::ExecutableFile, ABC, "src/bin"), rev(Kind::NestedRepository, SUB, "src/sub"),
                 rev(Kind::File, HELLO, "src/jin.toml"), rev(Kind::File, HELLO, "other/file"),
                 rev(Kind::File, HELLO, ".jin/index"), rev(Kind::Link, LINK, "src/link1"),
                 rev(Kind::Link, LINK_OTHER, "src/link3")],
            Ok(vec![file("src/bin", true, ABC), link("src/link1", "../target"), link("src/link2", "../target"),
                link("src/link3", "../other"),
                CoverEntry { path: "src/sub".into(), content: EntryContent::Submodule { commit: SUB.into(), uncommitted: vec![] } },
                file("src/z", false, HELLO)]),
            vec![vec![LINK.into(), LINK_OTHER.into()]], None,
        ),
        ("no links", vec![rev(Kind::File, HELLO, "src/file")], Ok(vec![file("src/file", false, HELLO)]), vec![], None),
        ("read error", vec![rev(Kind::Link, LINK, "src/link")], Err(EntriesError::Git("read failed".into())),
            vec![vec![LINK.into()]], None),
        // entry_digest_tests.rs:21 pins this digest for the blob id of "abc".
        ("pinned digest", vec![rev(Kind::File, ABC, "src/file")], Ok(vec![file("src/file", false, ABC)]),
            vec![], Some("37478d8720326282bd41b6c02edd710ec53b63c6880be1b9bba9212da5b82694")),
        (
            "65 distinct links, two batches",
            many.iter().rev().map(|id| rev(Kind::Link, id, &format!("src/{id}"))).collect(),
            Ok(many.iter().map(|id| link(&format!("src/{id}"), &format!("../{id}"))).collect()),
            vec![many[..64].to_vec(), many[64..].to_vec()], None,
        ),
    ];
    for (name, tree, expected, asked, digest) in rows {
        let calls = RefCell::new(Vec::new());
        let mut blobs = BTreeMap::from([(LINK.to_owned(), b"../target".to_vec()), (LINK_OTHER.to_owned(), b"../other".to_vec())]);
        blobs.extend(many.iter().map(|id| (id.clone(), format!("../{id}").into_bytes())));
        let read = |ids: &[String]| {
            calls.borrow_mut().push(ids.to_vec());
            if name == "read error" { return Err(EntriesError::Git("read failed".into())); }
            Ok(ids.iter().map(|id| blobs[id].clone()).collect())
        };
        let result = tree_ids(&tree, |path| path.starts_with("src/") || path.starts_with(".jin/"), &read);
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.into_inner(), asked, "{name}");
        if let Some(digest) = digest {
            assert_eq!(crate::entry_digest(&result.unwrap()[0]), digest, "{name}");
        }
    }
}
