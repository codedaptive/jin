use std::path::Path;

pub(crate) fn is_device(path: &Path) -> bool {
    let path = path.to_string_lossy();
    let component = path.rsplit(['\\', '/']).next().unwrap_or_default();
    let stem = component.split('.').next().unwrap_or_default().trim_end_matches([' ', '.']);
    match stem.to_ascii_uppercase().as_str() {
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" => true,
        name => name.strip_prefix("COM").or_else(|| name.strip_prefix("LPT")).is_some_and(|suffix| {
            let mut digits = suffix.chars();
            matches!((digits.next(), digits.next()), (Some('1'..='9' | '¹' | '²' | '³'), None))
        }),
    }
}
