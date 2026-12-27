pub fn cut_marker(cut: usize) -> String {
    let (head, tail) = crate::marker_ends::MARKER_ENDS;
    format!("{head}{cut}{tail}")
}

#[cfg(test)]
#[path = "cut_marker_tests.rs"]
mod tests;
