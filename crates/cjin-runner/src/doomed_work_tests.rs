use super::doomed_work;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn removes_idle_then_oldest_available() {
    let now = UNIX_EPOCH + Duration::from_secs(48 * 3600);
    for (case, ages, limit, keep, refused, expected) in [
        ("idle", vec![24, 25, 26], 8, "", "", vec!["2", "1"]),
        ("ninth", vec![1, 2, 3, 4, 5, 6, 7, 8, 9], 8, "", "", vec!["8"]),
        ("held", vec![1, 3, 2], 2, "", "1", vec!["1", "2"]),
        ("keep", vec![26, 2, 1], 2, "0", "", vec!["1"]),
        ("three", vec![1, 3, 3, 2, 3], 3, "", "", vec!["1", "2"]),
    ] {
        let folders: Vec<_> = ages.into_iter().enumerate().rev()
            .map(|(i, hours)| (PathBuf::from(i.to_string()), now - Duration::from_secs(hours * 3600)))
            .collect();
        let mut attempts = Vec::new();
        doomed_work(&folders, Path::new(keep), now, limit, |path| {
            attempts.push(path.to_str().unwrap().to_owned());
            path != Path::new(refused)
        });
        assert_eq!(attempts, expected, "{case}");
    }
}
