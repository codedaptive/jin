use crate::fixture::Fixture;
use crate::throwaway_repo::throwaway_repo;

pub(super) fn forget_repo() -> (Fixture, tempfile::TempDir, String) {
    let repo = throwaway_repo(&[
        ("jin.toml", "levels=['zut','zit','rit']\n"),
        ("crates/cjin/Cargo.toml", "[package]\nname = 'cjin'\nversion = '0.1.0'\n"),
        ("crates/cjin-procedure/Cargo.toml", "[package]\nname = 'cjin-procedure'\nversion = '0.1.0'\n"),
    ]);
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
    (Fixture::new(), repo, id)
}
