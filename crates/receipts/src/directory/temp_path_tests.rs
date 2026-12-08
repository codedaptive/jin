use std::path::Path;
use std::process;

use super::temp_path;

#[test]
fn temp_path_is_a_part_file_named_by_this_process_in_the_scratch_dir_and_never_repeats() {
    let scratch = Path::new("/store/.jin/tmp");
    let first = temp_path(scratch);
    let second = temp_path(scratch);
    for path in [&first, &second] {
        assert_eq!(path.parent(), Some(scratch), "{path:?}");
        let name = path.file_name().and_then(|name| name.to_str()).unwrap();
        assert!(name.starts_with(&format!("{}-", process::id())), "{name}");
        assert!(name.ends_with(".part"), "{name}");
    }
    assert_ne!(first, second);
}
