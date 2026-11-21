use super::run_scratch::RunScratch;

#[test]
fn run_scratch_drop_removes_its_folder_and_no_other() {
    let first = RunScratch::new().unwrap();
    let second = RunScratch::new().unwrap();
    let folder = first.log.parent().unwrap().to_path_buf();
    std::fs::write(&first.log, "output\n").unwrap();
    drop(first);
    assert!(!folder.exists());
    assert!(second.scratch.is_dir());
}
