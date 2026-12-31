// codechi:test zut
use crate::first_commit::first_commit;
use cjin_repo::Repo;

#[test]
fn returns_the_first_commit_or_the_no_commit_fault() {
    for (id, expected) in [
        (Some("abc123"), Ok("abc123")),
        (None, Err("4:This repository has no commit yet, so it has no store and no build folder, and Jin makes neither.\n\
            tool fault: no-commit; slower path: the repository's first commit, then the same command".to_string())),
    ] {
        let repo = Repo { top: Default::default(), id: id.map(str::to_owned) };
        assert_eq!(first_commit(&repo), expected, "id: {id:?}");
    }
}
