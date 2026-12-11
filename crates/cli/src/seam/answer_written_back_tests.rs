use std::collections::BTreeMap;
use std::fs;

use super::answer_written_back::answer_written_back;
use super::run_narrowing::run_narrowing;
use crate::args::RunArgs;
use crate::build_id::this_build;
use crate::integration::publish_receipt;
use crate::integration::scratch_repo::{Scratch, CHECK};
use crate::integration::staged_fixture_log::staged_fixture_log;
use receipts::{Answer, CheckRules, RunScope, Verdict};

/// The scratch check with id `Unit`, whose receipts sit in a folder its id maps to, not one named by the raw id.
const UNIT_CHECK: &str = "[[check]]\nid = \"Unit\"\nkind = \"command\"\nrun = \"git status\"\n";

macro_rules! write_back_case {
    ($name:ident, $case:literal) => {
        write_back_case!($name, $case, CHECK, "validation/jin/demo");
    };
    ($name:ident, $case:literal, $check:expr, $folder:literal) => {
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            repo.write("jin.toml", $check);
            repo.write("src/a.txt", "one\n");
            repo.add("jin.toml");
            repo.add("src/a.txt");
            let id = publish_receipt::publish_receipt(&repo.0, $check, Verdict::Proven, &[]);
            let path = repo.0.join(format!("{}/{id}.json", $folder));
            let receipt = receipts::read_receipt_file(&path).unwrap();
            fs::remove_file(&path).unwrap();
            let mut answer = Answer { receipt, in_directory: false };
            let mut expected_later = None;
            let mut other_path = None;
            if $case == "another build" {
                let sealed = receipts::seal_receipt_built(answer.receipt.clone(), "another-build");
                let mut other_store = receipts::open_store(&repo.0).unwrap();
                let staged = staged_fixture_log(&other_store, b"log");
                other_store.publish_staged(
                    &sealed, &["t_alpha".to_string()], RunScope::Whole, staged, &Default::default(),
                ).unwrap();
                let other = repo.0.join(format!("{}/{}.json", $folder, sealed.receipt.id));
                fs::remove_file(&other).unwrap();
                other_path = Some(other);
                answer.receipt = sealed.receipt;
            }
            let mut store = receipts::open_store(&repo.0).unwrap();
            if $case == "later" || $case == "later another build" {
                let mut later = answer.receipt.clone();
                later.time.started_ms += 1;
                let build = if $case == "later" { this_build() } else { "another-build" };
                let sealed = receipts::seal_receipt_built(later, build);
                let mut later_store = receipts::open_store(&repo.0).unwrap();
                let staged = staged_fixture_log(&later_store, b"log");
                later_store.publish_staged(
                    &sealed, &["t_alpha".to_string()], RunScope::Whole, staged, &Default::default(),
                ).unwrap();
                expected_later = Some(sealed.receipt.id);
            }
            let refused_id = answer.receipt.id.clone();
            let key = receipts::key_of(&answer.receipt);
            let files = [checks::CheckFile { path: "jin.toml".into(), text: $check.into() }];
            let check = checks::read_checks(&files, &|_| true).checks.remove(0);
            let narrowing = run_narrowing(&check, &repo.0, &RunArgs::default(), Vec::new(), BTreeMap::new());
            let result = answer_written_back(&mut store, &repo.0, answer, &key, &CheckRules::default(), &narrowing, false, false);
            match $case {
                "written" => {
                    let (found, file) = result.unwrap();
                    assert_eq!(found.receipt.id, refused_id);
                    assert!(found.in_directory);
                    assert_eq!(file.as_deref(), Some(format!("{}/{id}.json", $folder).as_str()));
                    assert!(path.is_file());
                }
                "later" => {
                    let (found, file) = result.unwrap();
                    assert_eq!(Some(found.receipt.id), expected_later);
                    assert!(found.in_directory);
                    assert_eq!(file, None);
                    assert!(!path.exists());
                }
                "later another build" => {
                    assert_eq!(result, None);
                    assert!(!path.exists());
                }
                "another build" => {
                    assert_eq!(result, None);
                    assert!(!other_path.unwrap().exists());
                }
                _ => unreachable!(),
            }
        }
    };
}

write_back_case!(answer_written_back_writes_receipt, "written");
write_back_case!(answer_written_back_uses_later_receipt, "later");
write_back_case!(answer_written_back_refuses_another_builds_receipt, "another build");
write_back_case!(answer_written_back_another_builds_later_receipt_stops_the_older, "later another build");
write_back_case!(
    answer_written_back_writes_receipt_in_the_mapped_folder,
    "written",
    UNIT_CHECK,
    "validation/jin/unit-4e545960f1bffc13"
);
