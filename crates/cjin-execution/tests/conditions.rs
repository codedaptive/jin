use cjin_execution::{blob_id, list_rows, platform, rows_from_reads, Evaluator, Watch};
use cjin_rows::{Row, DECL, LIST, STAT, WT};
use cjin_tree::CommitTree;

#[test]
fn worktree_cache_refreshes_and_preserves_kinds() {
    let tmp = tempfile::tempdir().unwrap();
    let eval = Evaluator::new(tmp.path());
    let path = tmp.path().join("x");
    assert_eq!(eval.now(WT, "x").hash, "-");
    std::fs::write(&path, "").unwrap();
    assert_eq!(eval.now(WT, "x").hash, "-");
    eval.forget();
    assert_eq!(blob_id(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    assert_eq!(eval.current(&Row::new(WT, "x", "old")), blob_id(b""));
    assert_eq!(eval.now(STAT, "x").hash, "f");
    assert_eq!(eval.now(DECL, "platform").hash, platform());
    assert_eq!(platform(), format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH));
}
#[test]
fn visible_listings_and_commit_states_override_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = ["dir/file".into()];
    let mut tree = CommitTree::from_paths(paths.iter());
    let expected = tree.list("dir");
    tree.states.insert("dir/file".into(), "abc".into());
    let at = Evaluator::at_commit(tmp.path(), tree);
    assert_eq!(at.now(WT, "dir/file").hash, "abc");
    assert_eq!(at.now(LIST, "dir").hash, expected);
    let live = Evaluator::with_visible(tmp.path(), CommitTree::from_paths(paths.iter()));
    assert_eq!(live.now(WT, "dir/file").hash, "-");
    assert_eq!(live.now(LIST, "dir").hash, expected);
}
#[test]
fn listing_skips_hidden_cache_and_target() {
    let tmp = tempfile::tempdir().unwrap();
    for d in ["src", "target", ".git", "__pycache__"] {
        std::fs::create_dir_all(tmp.path().join("root").join(d)).unwrap();
    }
    let rows = list_rows("root", &Evaluator::new(tmp.path()));
    assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["root", "root/src"]);
}
#[test]
fn skips_scratch_and_registers_missing_probes() {
    let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
    let path = cwd.join("absent-probe");
    let reads = [path.clone(), std::env::temp_dir().join("scratch")].into();
    let kinds = [(path, STAT)].into();
    let result = rows_from_reads(&reads, &kinds, &Evaluator::new(&cwd), &Default::default(), &[]);
    assert_eq!(result.rows, [Row::new(STAT, "absent-probe", "-")]);
    assert!(result.untracked.is_empty());
}
#[test]
fn watch_starts_with_empty_history() {
    let tmp = tempfile::tempdir().unwrap();
    let watch = Watch::start(tmp.path()).unwrap();
    assert_eq!(watch.take(), (Default::default(), false));
}
