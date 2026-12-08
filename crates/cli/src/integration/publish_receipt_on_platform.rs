use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::build_id::this_build;
use receipts::{CheckPart, CodePart, CoverEntry, CoverRules, EntryContent, LogPart, Outcome, Receipt, RunScope, TestsPart, TimePart};

fn collect(repo: &Path, dir: &Path, entries: &mut Vec<CoverEntry>) {
    for item in fs::read_dir(dir).unwrap() {
        let path = item.unwrap().path();
        let relative = path.strip_prefix(repo).unwrap();
        if relative == Path::new(".git") || relative == Path::new(".jin") || relative == Path::new("validation/jin") {
            continue;
        }
        if path.is_dir() {
            collect(repo, &path, entries);
        } else {
            entries.push(CoverEntry {
                path: crate::proof::repo_relative(repo, &path),
                content: EntryContent::file(false, fs::read(&path).unwrap()),
            });
        }
    }
}

pub(crate) fn publish_receipt_on_platform(
    repo: &Path,
    check_text: &str,
    verdict: receipts::Verdict,
    missing: &[&str],
    platform: &str,
) -> String {
    let files = [checks::CheckFile { path: "jin.toml".into(), text: check_text.into() }];
    let check = checks::read_checks(&files, &|_| true).checks.remove(0);
    let definition_hash = receipts::check_definition_hash_with_index(&check, &checks::CheckIndex::new(&files));
    let mut entries = Vec::new();
    collect(repo, repo, &mut entries);
    let rules = CoverRules::default();
    let hash = receipts::code_hash(&entries, &rules);
    let names = vec!["t_alpha".to_string()];
    // Six fields are left to the base; the literal still builds when receipts adds a field.
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart { id: check.id, kind: "command".into(), level: None, definition: Default::default(), definition_hash },
        code: CodePart { before: hash.clone(), after: hash, cover: "whole".into(), paths: vec![], files: receipts::file_digests(&entries, &rules), commit: None, clean: None, sealed: false, ..Default::default() },
        platform: platform.into(),
        tools: BTreeMap::new(),
        machine: "zit".into(),
        outcome: Outcome { verdict, reason: String::new(), exit_code: Some(0) },
        tests: TestsPart { passed: 1, failed: 0, skipped: 0, failures: vec![], list: receipts::test_list_hash(&names), earlier_list: None, missing: missing.iter().map(|s| (*s).to_string()).collect() },
        selection: "all".into(),
        time: TimePart { started_ms: receipts::now_ms(), wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 3, hash: "00".into() },
        ..Default::default()
    };
    let sealed = receipts::seal_receipt_built(receipt, this_build());
    receipts::open_store(repo).unwrap().publish(&sealed, &names, RunScope::Whole, b"log", &serde_json::json!([{ "name": "t_alpha" }])).unwrap();
    sealed.receipt.id
}
