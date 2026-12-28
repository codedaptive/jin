use super::Guard;

pub fn guard_contract(guard: &dyn Guard, settle: &dyn Fn(), starts_passed: bool) -> Result<(), String> {
    let before = steady(guard, "before its checks")?;
    if before != starts_passed {
        return Err(format!("the guard answered {before} before its checks ran, where {starts_passed} was due"));
    }
    settle();
    if !steady(guard, "after its checks")? {
        return Err("the guard did not answer passed after its checks passed: a guard that passed never goes back".into());
    }
    Ok(())
}

fn steady(guard: &dyn Guard, when: &str) -> Result<bool, String> {
    let first = guard.passed();
    let second = guard.passed();
    if first != second {
        return Err(format!("the guard answered {first} then {second} {when} with nothing run between"));
    }
    Ok(first)
}
