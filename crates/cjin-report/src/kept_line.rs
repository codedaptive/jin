use crate::{kept_clause::kept_clause, repeat_said};

pub fn kept_line(line: &str, kept: bool) -> String {
    let trimmed = line.trim_end();
    let unrepeated = trimmed.strip_suffix(repeat_said("").as_str());
    let mut bare = unrepeated.unwrap_or(trimmed).trim_end();
    while let Some(rest) = [kept_clause(true), kept_clause(false)].iter().find_map(|clause| bare.strip_suffix(clause)) {
        bare = rest.trim_end();
    }
    let end = if bare.ends_with('.') { "" } else { "." };
    let said = format!("{bare}{end} {}", kept_clause(kept));
    if unrepeated.is_some() { repeat_said(&said) } else { said }
}
