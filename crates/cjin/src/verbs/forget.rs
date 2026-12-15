//! `cjin forget`: clearing an error or dispute the machine caused.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_diff::diff_rows;
use cjin_store::*;
use cjin_store_db::open_store;

/// Marks every observation of the test's registrations that match the tree forgotten, so the next `prove`
/// decides afresh. Needs `--because "<reason>"`, which is recorded.
pub(crate) fn forget(args: &[String]) -> i32 {
    let test = args.iter().find(|a| !a.starts_with("--"));
    let because = args.iter().position(|a| a == "--because").and_then(|i| args.get(i + 1));
    let (Some(test), Some(because)) = (test, because) else {
        eprintln!("cjin: forget needs <test> --because \"<reason>\".");
        return 3;
    };
    let done = (|| -> Result<usize, String> {
        let ctx = open_context()?;
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::Write)?;
        let regs = db.all_registrations()?;
        // Registrations made a file at a time hold shared input groups; expand them before comparing with the tree.
        // An error that read nothing (a crash before any read, a deadline) has no rows and is the machine's to clear.
        let groups = db.all_groups()?;
        let keys: Vec<String> = regs
            .by_test
            .get(test)
            .into_iter()
            .flatten()
            .filter(|(_, rows)| {
                let rows = cjin_diff::expand_groups(rows, &groups);
                rows.is_empty() || diff_rows(&rows, &|r| ctx.evaluator.current(r)).is_empty()
            })
            .map(|(k, _)| k.clone())
            .collect();
        let count = db.forget_test(test, &keys)?;
        db.save_finding("forgotten", test, &[], because)?;
        Ok(count)
    })();
    match done {
        Ok(n) => {
            println!("forgot {n} observations of {test}.");
            0
        }
        Err(e) => super::problem(Default::default(), &e, false, false),
    }
}
