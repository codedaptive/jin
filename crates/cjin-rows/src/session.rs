//! Login metadata is not part of the environment shared by every test.

/// A named Python lookup, distinct from the unconditional env rows in 2.0.10.
pub const READ: &str = "env-read";

/// Jin supplies TMPDIR itself. Other session values can be inputs of a named lookup.
pub fn volatile(name: &str) -> bool {
    name == "TMPDIR" || lookup(name)
}

/// These names describe the launching shell, terminal, login or agent session.
pub fn lookup(name: &str) -> bool {
    matches!(name, "SSH_AUTH_SOCK" | "TERM_SESSION_ID" | "__CF_USER_TEXT_ENCODING"
            | "SECURITYSESSIONID" | "LaunchInstanceID" | "SHLVL" | "OLDPWD" | "PWD" | "_" | "COLORTERM")
        || ["TERM_PROGRAM", "XPC_", "ITERM_", "HERDR_", "CODEX_"].iter().any(|prefix| name.starts_with(prefix))
        || name.starts_with("CLAUDE") && name.contains("SESSION")
}

/// Stable declarations are inputs of both discovery and execution.
pub fn common(names: &[String]) -> impl Iterator<Item = &str> {
    names.iter().map(String::as_str).filter(|name| !volatile(name))
}

/// Only pytest can observe a lookup separately from the initial environment.
pub fn inherited(names: &[String], pytest: bool) -> Vec<String> {
    names.iter().filter(|name| !volatile(name) || pytest && lookup(name)).cloned().collect()
}
