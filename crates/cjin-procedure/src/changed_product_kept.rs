use crate::scope::Scope;
use crate::selection::Selection;
use crate::World;

pub(crate) fn changed_product_kept(
    world: &World,
    scope: &Scope,
    id: &str,
    file: &str,
    before: &Selection,
    include: bool,
) -> Result<bool, cjin_runner::RunFault> {
    Ok(crate::spare::listed_tests(world, scope, id, file, before, include)?.is_none_or(|tests| !tests.is_empty()))
}
