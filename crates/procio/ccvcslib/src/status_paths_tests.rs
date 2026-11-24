//! Expected values are the fork's statusPaths (4fdda779 src/extensions/host/fresh/checkpoint.ts:136-146) on the same
//! `git status --porcelain=v1 -z --no-renames` bytes, written out by hand.

use crate::status_paths::status_paths;

fn owned(paths: &[&[u8]]) -> Vec<Vec<u8>> {
    paths.iter().map(|path| path.to_vec()).collect()
}

#[test]
fn each_entry_gives_its_path_after_the_status_letters() {
    assert_eq!(status_paths(b" M a.ts\0?? b.ts\0D  c/d.ts\0"), owned(&[b"a.ts", b"b.ts", b"c/d.ts"]));
}

#[test]
fn a_name_that_is_not_utf8_comes_back_as_its_raw_bytes() {
    assert_eq!(status_paths(b"?? caf\xe9.ts\0"), owned(&[b"caf\xe9.ts"]));
}

#[test]
fn a_repeated_path_is_kept_twice() {
    assert_eq!(status_paths(b" M a.ts\0 M a.ts\0"), owned(&[b"a.ts", b"a.ts"]));
}

#[test]
fn a_last_entry_without_a_nul_still_counts() {
    assert_eq!(status_paths(b" M a.ts\0?? b.ts"), owned(&[b"a.ts", b"b.ts"]));
}

#[test]
fn entries_of_three_bytes_or_fewer_give_nothing() {
    assert_eq!(status_paths(b"?? \0\0 M\0 M x\0"), owned(&[b"x"]));
}

#[test]
fn empty_status_gives_no_paths() {
    assert_eq!(status_paths(b""), Vec::<Vec<u8>>::new());
}

#[test]
fn spaces_line_feeds_and_quotes_in_a_name_are_kept() {
    assert_eq!(status_paths(b"?? a b\nc\"d\r\0"), owned(&[b"a b\nc\"d\r"]));
}
