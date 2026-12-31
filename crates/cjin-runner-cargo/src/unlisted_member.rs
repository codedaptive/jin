use super::bounded_text::bounded_text;

#[cfg(test)]
#[path = "unlisted_member_tests.rs"]
mod tests;

pub(super) fn unlisted_member(error: &str) -> Option<String> {
    const REFUSAL: &str = "error: current package believes it's in a workspace when it's not";
    let (start, _) = error.match_indices(REFUSAL)
        .find(|&(at, _)| at == 0 || error[..at].ends_with('\n'))?;
    Some(format!(
        "1:Cargo refuses to list a package its workspace does not list: {}",
        bounded_text(error[start..].trim_end())
    ))
}
