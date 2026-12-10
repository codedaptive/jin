/// The host names a shared receipt must not hold, read from what running `hostname` gave: `Err(why)` when it could not
/// start, else whether it succeeded and what it printed. Gives the trimmed full name, then its first label when that
/// differs, keeping only names of three or more characters, since a shorter one would match by chance; a name read
/// whole but all short is an empty list, not an error. Returns `Err` naming hostname when it could not start, exited
/// non-zero or printed nothing. Starts no program.
pub fn host_names(ran: Result<(bool, Vec<u8>), String>) -> Result<Vec<String>, String> {
    let (success, stdout) = ran.map_err(|why| format!("hostname could not start: {why}"))?;
    if !success {
        return Err("hostname exited non-zero".to_string());
    }
    let full = String::from_utf8_lossy(&stdout).trim().to_string();
    if full.is_empty() {
        return Err("hostname printed nothing".to_string());
    }
    let first = full.split('.').next().unwrap_or_default().to_string();
    let mut names = vec![full];
    if names[0] != first {
        names.push(first);
    }
    names.retain(|name| name.chars().count() >= 3);
    Ok(names)
}
