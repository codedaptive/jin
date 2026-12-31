use crate::fault_line::fault_line;

pub(super) fn first_fault_last(earlier: Option<String>, stop: Option<String>, message: String) -> String {
    let split = earlier.as_deref().and_then(|text| {
        let lines: Vec<&str> = text.lines().collect();
        let end = lines.iter().position(|line| fault_line(line))?;
        Some((lines[..=end].join("\n"), lines[end + 1..].join("\n")))
    });
    let parts = match split {
        Some((first, rest)) => [Some(rest).filter(|rest| !rest.is_empty()), Some(message), stop, Some(first)],
        None => [earlier, stop, Some(message), None],
    };
    parts.into_iter().flatten().collect::<Vec<_>>().join("\n")
}
