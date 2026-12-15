//! `cjin show`: findings and gaps.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_rows::WT;
use cjin_store::*;
use cjin_store_db::open_store;
use std::collections::BTreeSet;

/// `--gaps`: every tracked source file no test is registered on. Otherwise the findings, newest last, then the
/// repository summary.
pub(crate) fn show(args: &[String]) -> i32 {
    let gaps = args.iter().any(|a| a == "--gaps");
    let shown = (|| -> Result<Vec<String>, String> {
        let ctx = open_context()?;
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly)?;
        if gaps {
            let regs = db.all_registrations()?;
            let groups = db.all_groups()?;
            let members: Vec<cjin_rows::Row> = groups.values().flatten().cloned().collect();
            let read: BTreeSet<&str> = regs
                .by_test
                .values()
                .flat_map(|r| r.values())
                .flatten()
                .chain(members.iter())
                .filter(|r| r.kind == WT)
                .map(|r| r.name.as_str())
                .collect();
            let source = |f: &&String| [".py", ".rs", ".go", ".swift", ".ts", ".php", ".pl"].iter().any(|e| f.ends_with(e));
            return Ok(ctx
                .tracked
                .iter()
                .filter(source)
                .filter(|f| !read.contains(f.as_str()))
                .map(|f| format!("{f} is read by no test."))
                .chain(db.pending_tests()?.into_iter().map(|(test, (reason, _))| format!("pending {test}: {reason}")))
                .collect());
        }
        db.findings()
            .map(|rows| rows.into_iter().map(|(kind, message)| format!("{kind}: {message}")).collect::<Vec<_>>())
            .and_then(|mut lines| {
                lines.extend(super::summary::summary(&db)?);
                Ok(lines)
            })
    })();
    match shown {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            0
        }
        Err(e) => super::problem(Default::default(), &e, false, false),
    }
}
