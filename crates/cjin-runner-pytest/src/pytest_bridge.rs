use crate::pytest::Pytest;
use cjin_execution::Execution;

#[allow(non_snake_case)]
pub fn Pytest(ctx: Execution<'_>) -> Pytest<'_> {
    Pytest::new(ctx)
}
