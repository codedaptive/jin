use std::fs;

use super::answer_written_back::answer_written_back;
use crate::integration::publish_receipt;
use crate::integration::scratch_repo::{Scratch, CHECK};
use receipts::{Answer, CheckRules, RunScope, Verdict};

macro_rules! write_back_case {
    ($name:ident, $case:literal) => {
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            repo.write("tensile.toml", CHECK);
            repo.write("src/a.txt", "one\n");
            repo.add("tensile.toml");
            repo.add("src/a.txt");
            let id = publish_receipt::publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
            let path = repo.0.join(format!("validation/tensile/demo/{id}.json"));
            let receipt = receipts::read_receipt_file(&path).unwrap();
            fs::remove_file(&path).unwrap();
            let mut store = receipts::open_store(&repo.0).unwrap();
            let answer = Answer { receipt, in_directory: false };
            let mut expected_later = None;
            if $case == "later" {
                let mut later = answer.receipt.clone();
                later.time.started_ms += 1;
                let sealed = receipts::seal_receipt(later);
                receipts::open_store(&repo.0).unwrap().publish(
                    &sealed, &["t_alpha".to_string()], RunScope::Whole, b"log", &Default::default(),
                ).unwrap();
                expected_later = Some(sealed.receipt.id);
            }
            let refused_id = answer.receipt.id.clone();
            let key = receipts::key_of(&answer.receipt);
            let result = answer_written_back(&mut store, answer, &key, &CheckRules::default(), false);
            match $case {
                "written" => {
                    let (found, file) = result.unwrap();
                    assert_eq!(found.receipt.id, refused_id);
                    assert!(found.in_directory);
                    assert_eq!(file.as_deref(), Some(format!("validation/tensile/demo/{id}.json").as_str()));
                    assert!(path.is_file());
                }
                "later" => {
                    let (found, file) = result.unwrap();
                    assert_eq!(Some(found.receipt.id), expected_later);
                    assert!(found.in_directory);
                    assert_eq!(file, None);
                    assert!(!path.exists());
                }
                _ => unreachable!(),
            }
        }
    };
}

write_back_case!(answer_written_back_writes_receipt, "written");
write_back_case!(answer_written_back_uses_later_receipt, "later");
