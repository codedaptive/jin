//! `cjin show`: the findings.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_store::*;
use cjin_store_db::open_store;

/// The findings, newest last; a runner root's last listing only when it failed (ruling 78). Nothing else is read: no verb loads the whole history.
pub(crate) fn show(args: &[String]) -> i32 {
    if let Some(other) = args.first() {
        eprintln!("cjin: show does not take {other}.");
        return 3;
    }
    let shown = (|| -> Result<Vec<String>, String> {
        let ctx = open_context(false)?;
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly)?;
        Ok(db.findings()?.into_iter().filter_map(|(kind, message)| {
            if kind != "listing" {
                return Some(format!("{kind}: {message}"));
            }
            let mut parts = message.splitn(3, '\t');
            let (root, _, why) = (parts.next()?, parts.next()?, parts.next()?);
            (!why.is_empty()).then(|| format!("listing: the tests of {root} could not be listed: {why}"))
        }).collect())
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
