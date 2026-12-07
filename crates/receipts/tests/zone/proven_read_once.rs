//! A commit read once for every check (`proof_at_commit`) keys each check exactly as the per-check path does:
//! `check_key` over `commit_entries` under the check's own paths (spec s7, s12).
use checks::{Check, CheckFile};
use receipts::{check_cover_paths, check_key, commit_entries, proof_at_commit};
use tempfile::tempdir;

use crate::git_support::{commit, git, write};

const GITLINK: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

/// Checks over shared files: `also`, `ignore`, a results file inside the cover, a glob, a link, a gitlink and a
/// pinned path.
const CHECKS: &str = "\
[[check]]\nid = \"pkg0\"\nrun = \"cargo test\"\ncovers = [\"pkg0\"]\nalso = [\"shared\"]\nignore = [\"*.md\"]\n\
[[check]]\nid = \"pkg1\"\nrun = \"cargo test\"\ncovers = [\"pkg1\"]\nalso = [\"shared\"]\n\
[[check]]\nid = \"pkg2\"\nrun = \"cargo test\"\ncovers = [\"pkg2\"]\nalso = [\"shared/\", \"pkg2/notes.md\"]\nignore = [\"*.md\"]\n\
[[check]]\nid = \"junit\"\nrun = \"make test\"\ncovers = [\"pkg1\"]\nrunner = \"junit\"\nresults = \"pkg1/report.xml\"\n\
[[check]]\nid = \"glob\"\nrun = \"cargo test\"\ncovers = [\"pkg*/src/*.rs\"]\n\
[[check]]\nid = \"lab\"\nrun = \"cargo test\"\ncovers = [\"lab\"]\nalso = [\"shared/s0.txt\"]\n\
[[check]]\nid = \"none\"\nrun = \"cargo test\"\ncovers = [\"missing\"]\n";

fn pinning(check: &Check) -> Vec<String> {
    if check.id == "lab" { vec!["outside/pinned.txt".to_owned()] } else { Vec::new() }
}

#[test]
fn proven_read_once_keys_each_check_as_its_own_read_does() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init"]);
    for i in 0..3 {
        for f in 0..3 {
            write(repo, &format!("pkg{i}/src/f{f}.rs"), &format!("fn f{i}_{f}() {{}}\n"));
        }
        write(repo, &format!("pkg{i}/notes.md"), "notes\n");
        write(repo, &format!("pkg{i}/same.txt"), "same bytes in every package\n");
    }
    for s in 0..4 {
        write(repo, &format!("shared/s{s}.txt"), &format!("shared {s}\n"));
    }
    write(repo, "pkg1/report.xml", "<testsuite/>");
    write(repo, "lab/target.txt", "shared/s1.txt");
    write(repo, "lab/run.txt", "lab\n");
    write(repo, "outside/pinned.txt", "pinned\n");
    write(repo, "outside/never.txt", "never covered by any check\n");
    write(repo, "validation/jin/unit/r.json", "{}");
    write(repo, "jin.toml", CHECKS);
    commit(repo, "tree");
    let link = git(repo, &["hash-object", "-w", "lab/target.txt"]);
    git(repo, &["update-index", "--add", "--cacheinfo", &format!("120000,{link},lab/link")]);
    git(repo, &["update-index", "--add", "--cacheinfo", &format!("160000,{GITLINK},pkg2/sub")]);
    git(repo, &["commit", "-m", "link and gitlink"]);
    let head = git(repo, &["rev-parse", "HEAD"]);

    let files = [CheckFile { path: "jin.toml".into(), text: CHECKS.into() }];
    let read = checks::read_checks(&files, &|_| true);
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let proof = proof_at_commit(repo, &head, &pinning).unwrap();
    assert_eq!(proof.checks.len(), read.checks.len());
    let wrong: Vec<String> = read
        .checks
        .iter()
        .filter_map(|check| {
            let under = check_cover_paths(check, &pinning(check));
            let own = check_key(&commit_entries(repo, &head, under.as_deref()).unwrap(), check, &files).unwrap();
            let once = &proof.checks.iter().find(|proved| proved.check == check.id).unwrap().key;
            (*once != own).then(|| format!("{}: once {once:?}, own read {own:?}", check.id))
        })
        .collect();
    assert!(wrong.is_empty(), "keys differ: {wrong:#?}");
    // Both sides above take each file's blob id from the same git tree (`tree_ids`, `tree_contents`), so the three
    // checks over the blob shared by every package's same.txt (its first use, a middle one and the last) are also held to code hashes made without the
    // crate: Python's hashlib over the bytes this test writes, each file's digest `sha256(kind tag + blob id)` with the
    // blob id from `git hash-object`, a submodule's the sha256 of `submodule\0`, its commit's length as 8 bytes
    // big-endian, then the commit; then sha256 over the sorted `path\0digest\n` lines.
    let pinned = [
        ("pkg0", "4155f8f5a0f78828e1a70769d34ca31fc04d41db0d71b446ff7b056007d3c91a"),
        ("pkg1", "341909fd275e1b3eb84a999e561e1d2ad571fe60630f9b9e6c1623e7751fca8e"),
        ("pkg2", "c987f15c35d30149e7ad5eab6fde96ed1165edeb51607cd4b8161fa39082acad"),
    ];
    for (id, code) in pinned {
        assert_eq!(proof.checks.iter().find(|proved| proved.check == id).unwrap().key.code, code, "{id}");
    }
}
