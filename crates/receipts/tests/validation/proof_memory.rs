//! Asserts that reading a commit of 1,000 files of 64 KiB through `proof_at_commit` counts under 4 MiB of extra heap
//! on the test thread. The threshold is held at proof_memory.rs:15, from the estimate of about 0.9 MB of paths, ids and
//! digests per 1,000 entries, with headroom; Orc-Jin #5478, for creator #5336. The figure is this thread's peak heap
//! while `extra_heap` arms the counting allocator. Allocations on other threads are never counted, even when their
//! buffers come back to this thread, and this thread dropping such a buffer lowers the count (saturating at zero), so
//! the figure can read low. It leaves out the raw stdout of git's ls-tree and cat-file answers, which ccvcslib's
//! reader threads fill (v0.6.2, src/git_run_child.rs:57-62); the blob copies `stored_contents` returns here count.
use std::fs;

use checks::CheckFile;
use tempfile::TempDir;

use super::{git::git, memory::extra_heap, write::write};

const THRESHOLD: usize = 4 * 1024 * 1024;

#[test]
fn proof_at_commit_uses_less_than_four_mib_extra_heap() {
    let repo = TempDir::new().unwrap();
    fs::create_dir(repo.path().join("src")).unwrap();
    let mut content = vec![b'x'; 64 * 1024];
    for i in 0..1000_u32 {
        content[..4].copy_from_slice(&i.to_be_bytes());
        fs::write(repo.path().join(format!("src/file-{i:04}")), &content).unwrap();
    }
    let text = "[[check]]\nid = \"heap-check\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";
    write(repo.path(), "jin.toml", text);
    git(repo.path(), &["init", "-q"]);
    git(repo.path(), &["add", "--all"]);
    git(repo.path(), &["commit", "-q", "-m", "heap"]);
    let head = git(repo.path(), &["rev-parse", "HEAD"]);

    let (proof, peak) = extra_heap(|| receipts::proof_at_commit(repo.path(), &head, &|_| Vec::new()).unwrap());
    assert!(proof.problems.is_empty(), "{:?}", proof.problems);
    assert_eq!(proof.checks.len(), 1);
    let files = [CheckFile { path: "jin.toml".into(), text: text.into() }];
    let first_check = checks::read_checks(&files, &|_| true).checks.into_iter().next().unwrap();
    let entries = receipts::commit_entries(repo.path(), &head, Some(&["src".to_owned()])).unwrap();
    assert_eq!(proof.checks[0].key, receipts::check_key(&entries, &first_check, &files).unwrap());
    println!("proof heap: {peak} bytes");
    assert!(peak < THRESHOLD, "proof heap: {peak} bytes, threshold {THRESHOLD} bytes");
}
