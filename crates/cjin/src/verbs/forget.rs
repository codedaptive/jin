//! `cjin forget`: clearing an error or dispute the machine caused.

use crate::context::open_context;
use crate::rows::diff_rows;
use crate::store::{all_registrations, forget_test, open_store, save_finding};
use ccsrv_db::OpenMode;

/// Marks every observation of the test's registrations that match the tree forgotten, so the next `prove`
/// decides afresh. Needs `--because "<reason>"`, which is recorded.
pub fn forget(args: &[String]) -> i32 {
    let test = args.iter().find(|a| !a.starts_with("--"));
    let because = args.iter().position(|a| a == "--because").and_then(|i| args.get(i + 1));
    let (Some(test), Some(because)) = (test, because) else {
        eprintln!("cjin: forget needs <test> --because \"<reason>\".");
        return 3;
    };
    let done = (|| -> Result<usize, String> {
        let ctx = open_context()?;
        let db = open_store(&ctx.repo.id, OpenMode::Write)?;
        let regs = all_registrations(&db)?;
        let keys: Vec<String> = regs
            .by_test
            .get(test)
            .into_iter()
            .flatten()
            .filter(|(_, rows)| !rows.is_empty() && diff_rows(rows, &ctx.evaluator).is_empty())
            .map(|(k, _)| k.clone())
            .collect();
        let count = forget_test(&db, test, &keys)?;
        save_finding(&db, "forgotten", test, &[], because)?;
        Ok(count)
    })();
    match done {
        Ok(n) => {
            println!("forgot {n} observations of {test}.");
            0
        }
        Err(e) => {
            eprintln!("cjin: {}", e.trim_start_matches("4:"));
            4
        }
    }
}
