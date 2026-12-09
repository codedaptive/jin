use super::{entry_digest, CoverEntry, EntryContent};

fn entry(content: EntryContent) -> CoverEntry {
    CoverEntry { path: "src/a".into(), content }
}

// Expected values computed outside the code: a file's blob id by `printf 'abc' | git hash-object --stdin`, then its
// digest by `printf 'file\0<blob id>' | shasum -a 256`; a link's and a submodule's by shasum over their framed bytes.

/// A row: what it shows, the entry's content, the expected digest.
type Row = (&'static str, EntryContent, &'static str);

const LF_ID: &str = "78981922613b2afb6025042ff6bd878ac1994e85";

#[test]
fn entry_digest_hashes_each_kind() {
    let rows: [Row; 7] = [
        (
            "plain file, blob id computed",
            EntryContent::file(false, b"abc".to_vec()),
            "37478d8720326282bd41b6c02edd710ec53b63c6880be1b9bba9212da5b82694",
        ),
        (
            "executable file, blob id computed",
            EntryContent::file(true, b"abc".to_vec()),
            "d6187b239bcb235fc981e514503d0cf23719f25b8b1be7df9e5836e93298aeca",
        ),
        (
            "LF file",
            EntryContent::file(false, b"a\n".to_vec()),
            "7a2c83dcfd043f04f364a1a6a8e2ebfd8c087c5640ecdafa4d0252e6f13cf82d",
        ),
        (
            "CRLF checkout whose stored blob is the LF one hashes as the commit",
            EntryContent::file_with_id(false, b"a\r\n".to_vec(), LF_ID.into()),
            "7a2c83dcfd043f04f364a1a6a8e2ebfd8c087c5640ecdafa4d0252e6f13cf82d",
        ),
        (
            "an edit to CRLF, no id given",
            EntryContent::file(false, b"a\r\n".to_vec()),
            "413be44b6682ac261bea3f925e36a88457209fadad8b47cf4432e52a81deb64b",
        ),
        (
            "link",
            EntryContent::Link { target: "../x".into() },
            "79c556d35b3f70e09bfc1eda6fb71e4055072ae990db21efe84c297ac68eb3e5",
        ),
        (
            "submodule frames its commit by length",
            EntryContent::Submodule { commit: "abc".into(), uncommitted: b"dirty".to_vec() },
            "9eaca92b0d73aec53efa1fffa44e03a66ea125f5d099a0681741c5ba2da4c674",
        ),
    ];
    for (name, content, expected) in rows {
        assert_eq!(entry_digest(&entry(content)), expected, "{name}");
    }
}

#[test]
fn the_same_bytes_in_different_kinds_never_collide() {
    let digests = [
        entry_digest(&entry(EntryContent::file(false, b"ab".to_vec()))),
        entry_digest(&entry(EntryContent::file(true, b"ab".to_vec()))),
        entry_digest(&entry(EntryContent::Link { target: "ab".into() })),
        entry_digest(&entry(EntryContent::Submodule { commit: "ab".into(), uncommitted: Vec::new() })),
        entry_digest(&entry(EntryContent::Submodule { commit: "a".into(), uncommitted: b"b".to_vec() })),
        entry_digest(&entry(EntryContent::Submodule { commit: String::new(), uncommitted: b"ab".to_vec() })),
    ];
    for (i, a) in digests.iter().enumerate() {
        for b in &digests[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
