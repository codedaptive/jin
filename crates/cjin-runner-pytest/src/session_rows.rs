use cjin_execution::Execution;
use cjin_rows::{session, Row};

pub(super) fn session_rows(ctx: &Execution<'_>, data: &str, rows: &mut Vec<Row>) -> Result<(), String> {
    let names: Vec<String> = serde_json::from_str(data).map_err(|_| "invalid pytest environment reads")?;
    for name in names {
        if session::lookup(&name) && !name.contains(['=', '\0']) {
            rows.push(ctx.evaluator.now(session::READ, &name));
        }
    }
    Ok(())
}
