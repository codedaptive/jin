use super::declared_checks::declared_checks;
use super::SeamError;
use crate::integration::scratch_repo::{Scratch, CHECK};

#[test]
fn declared_checks_reads_the_repository() {
    let outside = Scratch::new();
    assert_eq!(declared_checks(&outside.0).unwrap_err(), SeamError::NotGitRepo);

    let empty = Scratch::repo();
    assert_eq!(declared_checks(&empty.0).unwrap_err(), SeamError::NoCheckFile);

    let repo = Scratch::repo();
    repo.write("tensile.toml", CHECK);
    repo.add("tensile.toml");
    repo.write("src/a.txt", "one\n");
    let d = declared_checks(&repo.0).unwrap();
    let ids: Vec<&str> = d.checked.checks.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["demo"]);
}
