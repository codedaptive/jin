// codechi:test zut
use super::unit_paths;
use cjin_rows::{STAT, WT};
use cjin_tracer::{Process, Traced};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn process(parent: u32, image: PathBuf, paths: &[(PathBuf, &'static str)], unresolved: &[PathBuf]) -> Process {
    Process {
        parent, image, paths: paths.iter().cloned().collect(), writes: Default::default(),
        unresolved: unresolved.iter().cloned().collect(),
        removed: Default::default(), renamed: Default::default(),
        unresolved_removed: Default::default(),
        unresolved_rename_from: Default::default(), unresolved_rename_to: Default::default(),
    }
}

fn real(dir: &tempfile::TempDir) -> PathBuf {
    plain_path::plain(&dir.path().canonicalize().unwrap())
}

#[test]
fn unit_paths_marks_each_units_unresolved_inputs_under_their_partial_names() {
    let dir = tempfile::tempdir().unwrap();
    let given = dir.path();
    let read = given.join("blocked\0parent/read");
    let tool = given.join("blocked\0parent/tool");
    let owners = BTreeMap::from([(10, 0), (30, 1)]);
    let trace = Traced { processes: [
        (10, process(1, PathBuf::new(), &[(read.clone(), STAT)], &[])),
        (11, process(10, tool, &[(read, WT)], &[])),
        (30, process(1, PathBuf::new(), &[(given.join("other.rs"), STAT)], &[])),
        (40, process(1, PathBuf::new(), &[(given.join("blocked\0parent/unowned"), WT)], &[])),
    ].into(), ..Default::default() };

    let (paths, unresolved) = unit_paths(&owners, &trace, 2);

    let read = real(&dir).join("blocked\0parent/read");
    let tool = real(&dir).join("blocked\0parent/tool");
    assert_eq!(paths, [
        BTreeMap::from([(read.clone(), WT), (tool.clone(), WT)]),
        BTreeMap::from([(real(&dir).join("other.rs"), STAT)]),
    ]);
    assert_eq!(unresolved, [BTreeSet::from([read, tool]), BTreeSet::new()]);
}

#[cfg(unix)]
#[test]
fn unit_paths_does_not_key_again_a_path_the_trace_left_unresolved() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("real")).unwrap();
    std::os::unix::fs::symlink("real", dir.path().join("alias")).unwrap();
    let left = dir.path().join("alias/left");
    let image = dir.path().join("alias/tool");
    let read = [(left.clone(), WT), (dir.path().join("alias/keyed"), WT), (image.clone(), STAT)];
    let trace = Traced {
        processes: [(10, process(1, image.clone(), &read, &[left.clone(), image.clone()]))].into(),
        ..Default::default()
    };

    let (paths, unresolved) = unit_paths(&BTreeMap::from([(10, 0)]), &trace, 1);

    let keyed = real(&dir).join("real/keyed");
    assert_eq!(paths, [BTreeMap::from([(left.clone(), WT), (keyed, WT), (image.clone(), WT)])]);
    assert_eq!(unresolved, [BTreeSet::from([left, image])]);
}
