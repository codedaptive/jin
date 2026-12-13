//! `cjin show`: findings and gaps.

use crate::context::open_context;
use crate::rows::WT;
use crate::store::{all_registrations, open_store};
use ccsrv_db::{text_of, Db, OpenMode};
use std::collections::BTreeSet;

/// `--gaps`: every tracked source file no test is registered on. Otherwise the findings, newest last, then the
/// repository summary.
pub fn show(args: &[String]) -> i32 {
    let gaps = args.iter().any(|a| a == "--gaps");
    let shown = (|| -> Result<Vec<String>, String> {
        let ctx = open_context()?;
        let db = open_store(&ctx.repo.id, OpenMode::ReadOnly)?;
        if gaps {
            let regs = all_registrations(&db)?;
            let groups = crate::store::all_groups(&db)?;
            let members: Vec<crate::rows::Row> = groups.values().flatten().cloned().collect();
            let read: BTreeSet<&str> = regs.by_test.values().flat_map(|r| r.values()).flatten().chain(members.iter()).filter(|r| r.kind == WT).map(|r| r.name.as_str()).collect();
            let source = |f: &&String| [".py", ".rs", ".go", ".swift", ".ts", ".php", ".pl"].iter().any(|e| f.ends_with(e));
            return Ok(ctx.tracked.iter().filter(source).filter(|f| !read.contains(f.as_str())).map(|f| format!("{f} is read by no test.")).collect());
        }
        db.read(|store| {
            let mut rows = store.query("findings", None, &[], None, None).map_err(Db::kit)?;
            rows.sort_by_key(|r| ccsrv_db::int_of(r, "time"));
            Ok(rows.iter().map(|r| format!("{}: {}", text_of(r, "kind"), text_of(r, "message"))).collect::<Vec<_>>())
        })
        .map_err(|e| e.to_string())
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
        Err(e) => {
            eprintln!("cjin: {}", e.trim_start_matches("4:"));
            4
        }
    }
}
