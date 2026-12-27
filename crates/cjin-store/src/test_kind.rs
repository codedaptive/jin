use crate::RunnerKinds;

pub fn test_kind<'a>(kinds: &'a RunnerKinds, test: &str) -> Option<&'a str> {
    let (name, _) = test.split_once(':')?;
    if name.is_empty() {
        return None;
    }
    kinds.get(name).map(String::as_str)
}

#[cfg(test)]
#[path = "test_kind_tests.rs"]
mod tests;
