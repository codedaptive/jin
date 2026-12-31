use crate::Target;

pub(crate) fn unplaced_holders(saved: Option<&[String]>, target: &Target, present: impl Fn(&str) -> bool) -> Vec<String> {
    let kept: Vec<String> = saved.into_iter().flatten().filter(|f| target.holds(f) && present(f)).cloned().collect();
    if kept.is_empty() { target.files.clone() } else { kept }
}

#[cfg(test)]
#[path = "unplaced_holders_tests.rs"]
mod tests;
