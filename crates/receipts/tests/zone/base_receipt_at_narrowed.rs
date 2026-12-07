use tempfile::tempdir;

use receipts::{base_receipt_at_narrowed, check_key, current_platform, seal_receipt, seal_receipt_built, CoverEntry, EntryContent, Narrowing, RunScope, Verdict};
use crate::git_support::{commit, git, write};
use crate::support::receipt;

const CHECK: &str = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";

#[test]
fn flaky_base_receipt_counts_under_the_run_rules() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init"]);
    write(repo, "jin.toml", CHECK);
    write(repo, "src/main.txt", "app\n");
    commit(repo, "initial");
    let files = [checks::CheckFile { path: "jin.toml".into(), text: CHECK.into() }];
    let check = checks::read_checks(&files, &|_| true).checks[0].clone();
    let run_files = [checks::CheckFile { path: "jin.toml".into(), text: format!("{CHECK}flaky_ok = true\n") }];
    let run_check = checks::read_checks(&run_files, &|_| true).checks[0].clone();
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::file(false, b"app\n".to_vec()),
    }];
    let key = check_key(&covered, &check, &files).unwrap();
    let mut flaky = receipt(RunScope::Whole, &current_platform(), 1_000, Verdict::Flaky).0.receipt;
    flaky.check.id = "app".into();
    flaky.code.before = key.code.clone();
    flaky.code.after = key.code.clone();
    flaky.check.definition_hash = key.definition.clone();
    let sealed = seal_receipt_built(flaky, "ci");
    write(repo, &format!("validation/jin/app/{}.json", sealed.receipt.id), &sealed.text);
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "flaky receipt"]);
    let base_receipt: serde_json::Value = serde_json::from_str(&sealed.text).unwrap();
    let rows = [
        ("flaky does not count", &check, Narrowing::default(), None),
        ("caller accepts flaky", &check, Narrowing { flaky_ok: true, ..Default::default() }, Some(&base_receipt)),
        ("run check accepts flaky", &run_check, Narrowing::default(), Some(&base_receipt)),
    ];
    for (name, run_check, narrowing, expected) in rows {
        let reach = base_receipt_at_narrowed(repo, "HEAD", run_check, &key.definition, &|_| vec![], &narrowing).unwrap();
        assert_eq!(reach.as_ref().map(|reach| &reach.base_receipt), expected, "{name}");
    }
}

#[test]
fn base_receipt_at_narrowed_rows() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init"]);
    write(repo, "jin.toml", CHECK);
    write(repo, "src/main.txt", "app\n");
    commit(repo, "initial");
    let files = [checks::CheckFile { path: "jin.toml".into(), text: CHECK.into() }];
    let check = checks::read_checks(&files, &|_| true).checks[0].clone();
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::file(false, b"app\n".to_vec()),
    }];
    let key = check_key(&covered, &check, &files).unwrap();
    let proven = |started_ms| {
        let mut receipt = receipt(RunScope::Whole, &current_platform(), started_ms, Verdict::Proven).0.receipt;
        receipt.check.id = "app".into();
        receipt.code.before = key.code.clone();
        receipt.code.after = key.code.clone();
        receipt.check.definition_hash = key.definition.clone();
        receipt
    };
    // At the first receipts commit the older receipt is signed by build `ci` and the newer one carries no build
    // and no signature; the next commit adds a still newer receipt signed by build `other`.
    let signed = seal_receipt_built(proven(1_000), "ci");
    let unsigned = seal_receipt(proven(2_000));
    let other = seal_receipt_built(proven(3_000), "other");
    for (sealed, message) in [(&signed, None), (&unsigned, Some("receipts")), (&other, Some("other build"))] {
        write(repo, &format!("validation/jin/app/{}.json", sealed.receipt.id), &sealed.text);
        if let Some(message) = message {
            git(repo, &["add", "--all"]);
            git(repo, &["commit", "-m", message]);
        }
    }
    write(repo, "README", "later\n");
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "later"]);
    let other_id = Some(serde_json::Value::from(other.receipt.id.clone()));
    let rows = [
        ("newer unsigned shadows older signed", "HEAD~2", Narrowing::default(), None),
        ("newest of the asked build answers", "HEAD~1", Narrowing { build: Some("other".into()), ..Default::default() }, other_id),
        ("newer attempt of another build stands", "HEAD~1", Narrowing { build: Some("ci".into()), ..Default::default() }, None),
    ];
    for (case, base, narrowing, expected) in rows {
        let reach = base_receipt_at_narrowed(repo, base, &check, &key.definition, &|_| vec![], &narrowing).unwrap();
        assert_eq!(reach.map(|reach| reach.base_receipt["id"].clone()), expected, "{case}");
    }
}

#[test]
fn a_refused_entry_in_the_check_folders_leaves_no_base() {
    let bad_shape = r#"{"id":"37a76343c8e3c695","foo":1}"#;
    let rows = [
        ("bad shape", "validation/jin/app/37a76343c8e3c695.json", Some(bad_shape), false),
        ("name mismatch", "validation/jin/app/0000000000000000.json", None, false),
        ("not json", "validation/jin/app/6eaa04fe3e6e095c.json", Some("{\"half\": "), false),
        ("outside the check's folders", "validation/jin/other/37a76343c8e3c695.json", Some(bad_shape), true),
    ];
    for (name, path, text, outside) in rows {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        git(repo, &["init"]);
        write(repo, "jin.toml", CHECK);
        write(repo, "src/main.txt", "app\n");
        commit(repo, "initial");
        let files = [checks::CheckFile { path: "jin.toml".into(), text: CHECK.into() }];
        let check = checks::read_checks(&files, &|_| true).checks[0].clone();
        let covered = [CoverEntry {
            path: "src/main.txt".into(),
            content: EntryContent::file(false, b"app\n".to_vec()),
        }];
        let key = check_key(&covered, &check, &files).unwrap();
        let proven = |started_ms| {
            let mut receipt = receipt(RunScope::Whole, &current_platform(), started_ms, Verdict::Proven).0.receipt;
            receipt.check.id = "app".into();
            receipt.code.before = key.code.clone();
            receipt.code.after = key.code.clone();
            receipt.check.definition_hash = key.definition.clone();
            receipt
        };
        let readable = seal_receipt_built(proven(1_000), "ci");
        let mismatch = seal_receipt_built(proven(2_000), "ci");
        write(repo, &format!("validation/jin/app/{}.json", readable.receipt.id), &readable.text);
        write(repo, path, text.unwrap_or(&mismatch.text));
        commit(repo, "receipts");
        let reach = base_receipt_at_narrowed(repo, "HEAD", &check, &key.definition, &|_| vec![], &Narrowing::default()).unwrap();
        let expected = outside.then(|| readable.receipt.id.clone().into());
        assert_eq!(reach.map(|reach| reach.base_receipt["id"].clone()), expected, "{name}");
    }
}

#[test]
fn an_unreadable_newest_base_receipt_leaves_no_base() {
    let rows = [
        ("hashed folder", "app", "validation/jin/app", 1),
        ("legacy folder", "App", "validation/jin/App", 2),
    ];
    for (name, check_id, newer_folder, candidate_count) in rows {
        let folders = receipts::check_folder_candidates(check_id);
        assert_eq!(folders.len(), candidate_count, "{name}");
        let dir = tempdir().unwrap();
        let repo = dir.path();
        git(repo, &["init"]);
        let check_text = format!("[[check]]\nid = \"{check_id}\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n");
        write(repo, "jin.toml", &check_text);
        write(repo, "src/main.txt", "app\n");
        commit(repo, "initial");
        let files = [checks::CheckFile { path: "jin.toml".into(), text: check_text }];
        let check = checks::read_checks(&files, &|_| true).checks[0].clone();
        let covered = [CoverEntry {
            path: "src/main.txt".into(),
            content: EntryContent::file(false, b"app\n".to_vec()),
        }];
        let key = check_key(&covered, &check, &files).unwrap();
        let proven = |started_ms| {
            let mut receipt = receipt(RunScope::Whole, &current_platform(), started_ms, Verdict::Proven).0.receipt;
            receipt.check.id = check_id.into();
            receipt.code.before = key.code.clone();
            receipt.code.after = key.code.clone();
            receipt.check.definition_hash = key.definition.clone();
            receipt
        };
        let older = seal_receipt_built(proven(1_000), "ci");
        let newer = seal_receipt_built(proven(2_000), "ci");
        write(repo, &format!("{}/{}.json", folders[0], older.receipt.id), &older.text);
        let newer_path = format!("{newer_folder}/{}.json", newer.receipt.id);
        write(repo, &newer_path, &newer.text);
        commit(repo, "receipts");
        let reach = base_receipt_at_narrowed(repo, "HEAD", &check, &key.definition, &|_| vec![], &Narrowing::default()).unwrap();
        assert_eq!(reach.map(|reach| reach.base_receipt["id"].clone()), Some(newer.receipt.id.clone().into()), "{name}: readable");

        let blob = git(repo, &["rev-parse", &format!("HEAD:{newer_path}")]);
        std::fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..])).unwrap();
        let reach = base_receipt_at_narrowed(repo, "HEAD", &check, &key.definition, &|_| vec![], &Narrowing::default()).unwrap();
        assert_eq!(reach, None, "{name}: unreadable");
    }
}
