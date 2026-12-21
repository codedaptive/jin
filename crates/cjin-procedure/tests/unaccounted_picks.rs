// codechi:test zit
mod stand_ins;

use cjin_runner::RunError;
use stand_ins::{id, ran, Repo};

fn check(row: &str) {
    let mut repo = Repo::new();
    let file = "a/test_one.py";
    let test = id(file);
    if ["deleted", "answered", "sparse"].contains(&row) {
        if row == "answered" {
            repo.listing_rows = true;
            repo.reads.insert(test.clone(), vec!["a/data.txt".into()]);
        }
        if row == "sparse" {
            for map in [&mut repo.states, &mut repo.base] {
                map.insert("a/data.py".into(), "1".into());
            }
            repo.reads.insert(test.clone(), vec!["a/data.py".into()]);
        }
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert!(ran(&first).contains(&test), "{row}: {}", first.text());
    }
    match row {
        "deleted" => {
            repo.states.remove(file);
            repo.outcomes.remove(&test);
        }
        "pending" => repo.bounded.push(test.clone()),
        "answered" => repo.uncertain.push(file.into()),
        "sparse" => {
            repo.sparse.push(file.into());
            repo.edit("a/data.py", "2");
        }
        "unaccounted" => { repo.errors.insert(test.clone(), RunError::gone(&test)); }
        _ => unreachable!(),
    }
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    let internal = report.faults.iter().any(|fault| fault.reason == "internal");
    match row {
        "unaccounted" => {
            assert_eq!(report.exit, 4, "{row}: {}", report.text());
            assert!(internal, "{row}: {}", report.text());
            assert!(report.findings.iter().any(|line| line.contains(&test)), "{row}: {}", report.text());
        }
        "sparse" => {
            assert!(report.left_out.iter().any(|(id, _)| id == &test), "{row}: {}", report.text());
            assert!(!internal, "{row}: {}", report.text());
        }
        _ => {
            assert_ne!(report.exit, 4, "{row}: {}", report.text());
            assert!(!internal, "{row}: {}", report.text());
            match row {
                "deleted" => assert!(!ran(&report).contains(&test), "{row}: {}", report.text()),
                "pending" => assert!(report.pending.iter().any(|(case, _)| case.id == test), "{row}: {}", report.text()),
                "answered" => assert!(report.answered.iter().any(|(case, _)| case.id == test), "{row}: {}", report.text()),
                _ => unreachable!(),
            }
        }
    }
}

macro_rules! rows {
    ($($name:ident: $row:literal),+ $(,)?) => {
        $(#[test] fn $name() { check($row); })+
    };
}

rows! {
    a_picked_test_that_ends_neither_run_nor_answered_is_not_a_pass: "unaccounted",
    a_deleted_test_is_a_true_drop: "deleted",
    a_bounded_test_remains_pending: "pending",
    a_spared_test_is_answered: "answered",
    a_sparse_test_is_left_out: "sparse",
}
