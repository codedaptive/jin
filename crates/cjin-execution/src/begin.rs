use super::{Begun, Execution};

pub fn begin(ctx: &Execution<'_>) -> Begun {
    let started = std::time::SystemTime::now();
    ctx.evaluator.forget();
    Begun { started, outside: ctx.evaluator.declared_outside_rows() }
}
