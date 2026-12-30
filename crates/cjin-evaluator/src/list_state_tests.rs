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
fn list_state_is_unreadable_for_malformed_member_names() {
    use std::ffi::OsString;
    #[cfg(target_os = "linux")]
    use std::os::unix::ffi::OsStringExt;

    for name in [
        OsString::from("x\u{fffd}"),
        #[cfg(target_os = "linux")]
        OsString::from_vec(vec![b'x', 0xff]),
    ] {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(&name), b"x").unwrap();
        assert_eq!(list_state(folder.path(), |_, _| false), UNREADABLE, "{name:?}");
    }
}

#[test]
fn visible_listing_of_a_gone_folder_is_absent_even_when_filtered() {
    let folder = tempfile::tempdir().unwrap();
    let files = ["gone/tracked".to_string()];
    let tree = cjin_tree::CommitTree::from_paths(files.iter());
    let evaluator = super::Evaluator::with_visible(folder.path(), tree, &files.into_iter().collect());
    for hash in ["", "names:old/output"] {
        assert_eq!(evaluator.current(&Row::new(LIST, "gone", hash)), ABSENT, "{hash}");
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
fn commit_listing_with_only_passed_over_children_is_absent_even_when_filtered() {
    let files = ["nested/__pycache__/entry.pyc".to_string()];
    let tree = cjin_tree::CommitTree::from_paths(files.iter());
    let evaluator = super::Evaluator::at_commit(std::path::Path::new("."), tree);
    for hash in ["", "names:old/output"] {
        assert_eq!(evaluator.current(&Row::new(LIST, "nested", hash)), ABSENT, "{hash}");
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
