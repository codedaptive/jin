use super::{entry_digest, CoverEntry, EntryContent};

fn entry(content: EntryContent) -> CoverEntry {
    CoverEntry { path: "src/a".into(), content }
}

// Expected digests computed outside the code, e.g. `printf 'file\0abc' | shasum -a 256`.

#[test]
fn a_plain_file_is_tagged_file() {
    let digest = entry_digest(&entry(EntryContent::File { executable: false, bytes: b"abc".to_vec() }));
    assert_eq!(digest, "40eb29fe4dafad4ea73cb8aebd0e3068407b0faeabd04394dccde1e4f5cf329c");
}

#[test]
fn an_executable_file_is_tagged_exec() {
    let digest = entry_digest(&entry(EntryContent::File { executable: true, bytes: b"abc".to_vec() }));
    assert_eq!(digest, "a080a5022d6064001b1fbb17912bfe84b0e5b570004b6dfb72043add7b594b5c");
}

#[test]
fn a_link_is_tagged_link() {
    let digest = entry_digest(&entry(EntryContent::Link { target: "../x".into() }));
    assert_eq!(digest, "79c556d35b3f70e09bfc1eda6fb71e4055072ae990db21efe84c297ac68eb3e5");
}

#[test]
fn a_submodule_frames_its_commit_by_length() {
    let digest = entry_digest(&entry(EntryContent::Submodule {
        commit: "abc".into(),
        uncommitted: b"dirty".to_vec(),
    }));
    assert_eq!(digest, "9eaca92b0d73aec53efa1fffa44e03a66ea125f5d099a0681741c5ba2da4c674");
}

#[test]
fn the_same_bytes_in_different_kinds_never_collide() {
    let digests = [
        entry_digest(&entry(EntryContent::File { executable: false, bytes: b"ab".to_vec() })),
        entry_digest(&entry(EntryContent::File { executable: true, bytes: b"ab".to_vec() })),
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
