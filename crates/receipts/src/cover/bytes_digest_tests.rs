use super::{bytes_digest, CoverEntry, EntryContent};

fn entry(content: EntryContent) -> CoverEntry {
    CoverEntry { path: "src/a".into(), content }
}

// Expected digests computed outside the code, by shasum over the framed bytes, e.g.
// `printf 'file\0abc' | shasum -a 256`.

/// A row: what it shows, the entry's content, the expected digest.
type Row = (&'static str, EntryContent, &'static str);

#[test]
fn bytes_digest_tags_each_kind() {
    let rows: [Row; 5] = [
        (
            "plain file",
            EntryContent::file(false, b"abc".to_vec()),
            "40eb29fe4dafad4ea73cb8aebd0e3068407b0faeabd04394dccde1e4f5cf329c",
        ),
        (
            "plain file with an id: the id is ignored",
            EntryContent::file_with_id(false, b"abc".to_vec(), "0000000000000000000000000000000000000000".into()),
            "40eb29fe4dafad4ea73cb8aebd0e3068407b0faeabd04394dccde1e4f5cf329c",
        ),
        (
            "executable",
            EntryContent::file(true, b"abc".to_vec()),
            "a080a5022d6064001b1fbb17912bfe84b0e5b570004b6dfb72043add7b594b5c",
        ),
        (
            "link",
            EntryContent::Link { target: "../x".into() },
            "79c556d35b3f70e09bfc1eda6fb71e4055072ae990db21efe84c297ac68eb3e5",
        ),
        (
            "submodule",
            EntryContent::Submodule { commit: "abc".into(), uncommitted: b"dirty".to_vec() },
            "9eaca92b0d73aec53efa1fffa44e03a66ea125f5d099a0681741c5ba2da4c674",
        ),
    ];
    for (name, content, expected) in rows {
        assert_eq!(bytes_digest(&entry(content)), expected, "{name}");
    }
}
