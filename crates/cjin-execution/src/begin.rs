use super::Execution;

pub fn begin(ctx: &Execution<'_>) -> std::time::SystemTime {
    let started = std::time::SystemTime::now();
    ctx.evaluator.forget();
    started
}
