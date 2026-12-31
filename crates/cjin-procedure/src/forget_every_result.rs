use crate::store_write_fault::store_write_fault;
use cjin_store::Observations;

pub(crate) fn forget_every_result<S: Observations + ?Sized>(store: &S, tests: &[String]) -> Result<(), String> {
    store.clear_tests(tests).map(|_| ()).map_err(|e| store_write_fault(&e))
}

#[cfg(test)]
#[path = "forget_every_result_tests.rs"]
mod tests;
