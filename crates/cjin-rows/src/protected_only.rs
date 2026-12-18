use crate::PROTECTED;

pub fn protected_only(message: &str) -> bool {
    let Some((id, rest)) = message.split_once(": the tracer could not see ") else { return false };
    if id.contains(". ") {
        return false;
    }
    let Some((programs, tail)) = rest.split_once(". Its reads are unknown. Use a traceable copy of the program.") else {
        return false;
    };
    if !programs.split(", ").all(|entry| entry.len() > PROTECTED.len() && entry.ends_with(PROTECTED)) {
        return false;
    }
    tail.is_empty() || tail.strip_prefix(" Homebrew provides traceable copies through ")
        .and_then(|names| names.strip_suffix('.'))
        .is_some_and(|names| !names.is_empty() && !names.contains(". "))
}
