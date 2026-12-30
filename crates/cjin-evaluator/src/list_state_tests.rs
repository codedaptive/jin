// codechi:test zut
use super::list_state;
use cjin_rows::{Row, RowSource, ABSENT, LIST, UNREADABLE};
use std::os::unix::net::UnixListener;

#[test]
fn list_state_is_unreadable_for_a_socket_or_a_file_absent_for_a_missing_path_and_neither_for_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    let _listener = UnixListener::bind(folder.path().join("socket")).unwrap();
    std::fs::create_dir(folder.path().join("empty")).unwrap();
    std::fs::write(folder.path().join("file"), "x").unwrap();
    for (name, unreadable, absent) in [("socket", true, false), ("missing", false, true), ("empty", false, false), ("file", true, false)] {
        let state = list_state(&folder.path().join(name), |_, _| false);
        assert_eq!((state.starts_with(UNREADABLE), state == ABSENT), (unreadable, absent), "{name}: {state}");
    }
}

#[test]
fn exclude_outputs_filters_only_the_output_in_the_listed_folder() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("out.txt"), "output").unwrap();
    std::fs::write(folder.path().join("keep.rs"), "input").unwrap();
    std::fs::create_dir(folder.path().join("sub")).unwrap();
    std::fs::write(folder.path().join("sub/out.txt"), "output").unwrap();
    let evaluator = super::Evaluator::new(folder.path());
    let plain = evaluator.now(LIST, ".");
    for (output, filtered) in [("out.txt", true), ("sub/out.txt", false)] {
        let mut rows = [plain.clone()];
        evaluator.exclude_outputs(&mut rows, &[output.to_string()].into());
        assert_eq!(rows[0].hash.ends_with("/out.txt"), filtered, "{output}");
        assert_eq!(rows[0].hash != plain.hash, filtered, "{output}");
    }
}

#[test]
fn empty_git_listing_keeps_only_the_root() {
    for (key, expected) in [(".", "names:e3b0c44298fc1c149afbf4c8"), ("transient", ABSENT)] {
        assert_eq!(super::stored_list_digest(key, true, Some(std::iter::empty())), expected, "{key}");
    }
}

#[test]
fn current_finds_a_filtered_top_listing_in_a_commit_tree() {
    let tree = cjin_tree::CommitTree {
        states: Default::default(),
        members: [(".".into(), Default::default())].into(),
    };
    let evaluator = super::Evaluator::at_commit(std::path::Path::new("."), tree);
    assert_eq!(
        evaluator.current(&Row::new(LIST, ".", "names:old/excluded")),
        "names:e3b0c44298fc1c149afbf4c8/excluded"
    );
}
