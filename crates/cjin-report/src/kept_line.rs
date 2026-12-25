use crate::kept_clause::kept_clause;

pub fn kept_line(line: &str, kept: bool) -> String {
    let mut bare = line.trim_end();
    while let Some(rest) = [kept_clause(true), kept_clause(false)].iter().find_map(|clause| bare.strip_suffix(clause)) {
        bare = rest.trim_end();
    }
    let end = if bare.ends_with('.') { "" } else { "." };
    format!("{bare}{end} {}", kept_clause(kept))
}
