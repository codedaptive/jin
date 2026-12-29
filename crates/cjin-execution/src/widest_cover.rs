use crate::Execution;
use cjin_cases::ToolFault;
use cjin_rows::{written_name, Row, LIST, OUT, WT};
use std::collections::BTreeSet;
use std::ffi::OsStr;

pub fn widest_cover(ctx: &Execution<'_>) -> Result<Vec<Row>, (ToolFault, String)> {
    let home = std::env::var_os(cjin_cases::home_var(cfg!(windows)));
    covered(ctx, home.as_deref())
}

fn covered(ctx: &Execution<'_>, home: Option<&OsStr>) -> Result<Vec<Row>, (ToolFault, String)> {
    let mut dirs = BTreeSet::from([written_name("")]);
    let mut rows = Vec::new();
    for file in ctx.tracked {
        rows.push(ctx.evaluator.now(WT, file));
        dirs.extend(file.match_indices('/').map(|(end, _)| &file[..end]));
    }
    rows.extend(dirs.into_iter().map(|dir| ctx.evaluator.now(LIST, dir)));
    let mut seen = BTreeSet::new();
    let mut first = None;
    let mut causes = Vec::new();
    for entry in &ctx.config.outside {
        match cjin_cases::outside_name(ctx.evaluator.top(), home, entry)
            .map(|path| path.to_string_lossy().into_owned())
        {
            Ok(name) if seen.insert(name.clone()) => rows.push(ctx.evaluator.now(OUT, &name)),
            Ok(_) => {}
            Err((fault, cause)) => {
                first.get_or_insert(fault);
                causes.push(cause);
            }
        }
    }
    if let Some(fault) = first {
        return Err((fault, causes.join("\n")));
    }
    for name in ctx.evaluator.outside_files() {
        if seen.insert(name.clone()) {
            rows.push(ctx.evaluator.now(OUT, &name));
        }
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "widest_cover_tests.rs"]
mod tests;
