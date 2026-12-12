use std::fs;
use std::path::{Path, PathBuf};

use crate::support::{ccjin, git, new_repo, only_receipt_id, run_case, write_file, Checks, World};

const CHECK: &str = "[[check]]\nid = \"many\"\nkind = \"command\"\nrun = \"git status\"\ncovers = [\"src/\"]\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_41_names_changed_files_without_per_file_receipts() {
    run_case(41, |w, c| {
        let repo = new_repo(w, "fortyone", &[("jin.toml", CHECK), (".gitignore", "target/\nout/\n/.jin/\n/validation/\n"), ("src/lib.rs", "")]);
        for n in 0..2000 {
            write_file(&repo, &format!("src/file{n:04}.txt"), "original\n");
        }
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "-m", "covered files"]);
        let first = ccjin(w, &repo, &["run"]);
        c.check(first.code == Some(0), &format!("first run succeeds: {}", first.shown()));
        let file = receipt_path(&repo);
        let mut original = receipts::read_receipt_file(&file).unwrap();
        c.check(original.code.clean == Some(true), "the first receipt was made from a clean folder");
        c.check(original.code.files.is_empty(), "the receipt holds no per-file digests");
        c.check(fs::metadata(&file).unwrap().len() < 8192, "the receipt is under 8 KB");
        c.check(original.outcome.verdict == receipts::Verdict::Proven && original.tests.failed == 0 && original.tests.failures.is_empty(), "the receipt is proven with no failing test");
        if original.code.files.is_empty() {
            let under = vec!["src".to_owned()];
            let entries = receipts::commit_entries(&repo, original.code.commit.as_deref().unwrap(), Some(&under)).unwrap();
            original.code.files = receipts::file_digests(&entries, &receipts::CoverRules::default());
        }
        write_file(&repo, "src/file1234.txt", "edited\n");
        replace_receipt(&file, &original, false);
        fs::remove_dir_all(repo.join(".jin")).unwrap();
        names(c, w, &repo, "clean commit after store deletion");
        replace_receipt(&receipt_path(&repo), &original, true);
        fs::remove_dir_all(repo.join(".jin")).unwrap();
        names(c, w, &repo, "earlier receipt files");
        dirty_receipt(c, w, &repo);
    });
}

fn receipt_path(repo: &Path) -> PathBuf {
    repo.join("validation/jin/many").join(format!("{}.json", only_receipt_id(repo, "many")))
}

fn replace_receipt(path: &Path, original: &receipts::Receipt, legacy: bool) {
    let mut receipt = original.clone();
    if !legacy {
        receipt.code.files.clear();
    }
    let build = receipt.build.clone().unwrap();
    let sealed = receipts::seal_receipt_built(receipt, &build);
    fs::remove_file(path).unwrap();
    fs::write(path.with_file_name(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();
}

fn names(c: &mut Checks, w: &World, repo: &Path, label: &str) {
    let status = ccjin(w, repo, &["status", "--json"]);
    let report: serde_json::Value = serde_json::from_str(&status.stdout).unwrap();
    let named = status.code == Some(6) && report["checks"][0]["changed"] == serde_json::json!(["src/file1234.txt"]);
    c.check(named, &format!("{label}: status names src/file1234.txt, saw {}", status.shown()));
}

fn dirty_receipt(c: &mut Checks, w: &World, repo: &Path) {
    let first = ccjin(w, repo, &["run"]);
    c.check(first.code == Some(0), &format!("run on uncommitted edits succeeds: {}", first.shown()));
    let path = receipt_path(repo);
    let receipt = receipts::read_receipt_file(&path).unwrap();
    c.check(receipt.code.clean == Some(false), "the second receipt was made with uncommitted edits");
    replace_receipt(&path, &receipt, false);
    fs::remove_dir_all(repo.join(".jin")).unwrap();
    write_file(repo, "src/file1234.txt", "edited again\n");
    let status = ccjin(w, repo, &["status", "--json"]);
    let report: serde_json::Value = serde_json::from_str(&status.stdout).unwrap();
    let check = &report["checks"][0];
    c.check(status.code == Some(6) && check["changed"] == serde_json::json!([]) && check["changed_not_known"] == true && check["verdict"] == "unproven", &format!("dirty receipt with no store: changed files not known, saw {}", status.shown()));
    let text = ccjin(w, repo, &["status"]);
    c.check(text.stdout.contains("which files is not known here"), &format!("status says which files is not known, saw {}", text.shown()));
    let before = only_receipt_id(repo, "many");
    let run = ccjin(w, repo, &["run"]);
    c.check(run.code == Some(0) && only_receipt_id(repo, "many") != before, &format!("run executes the check and writes a new receipt, saw {}", run.shown()));
}
