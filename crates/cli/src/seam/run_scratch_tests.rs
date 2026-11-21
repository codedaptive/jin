use super::run_scratch::RunScratch;

#[test]
fn run_scratch_makes_a_folder_of_its_own_under_the_temporary_folder() {
    let first = RunScratch::new().unwrap();
    let second = RunScratch::new().unwrap();
    let folder = first.log.parent().unwrap().to_path_buf();
    assert!(folder.starts_with(std::env::temp_dir()), "{folder:?}");
    assert_eq!(first.scratch.parent(), Some(folder.as_path()));
    assert!(first.scratch.is_dir());
    assert!(!first.log.exists());
    assert_ne!(second.log.parent(), Some(folder.as_path()));
}
