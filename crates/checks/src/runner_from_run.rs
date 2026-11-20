//! Works out a test check's runner from its command, when the file names none.

/// The runner `run` implies, by the program's base name and the words after it; `None` when nothing matches.
/// `cargo` with a later `test` or `nextest` is `cargo`.
pub fn runner_from_run(run: &[String]) -> Option<&'static str> {
    let (first, rest) = run.split_first()?;
    let program = first.rsplit('/').next().unwrap_or(first);
    let has = |word: &str| rest.iter().any(|w| w == word);
    match program {
        "cargo" if has("test") || has("nextest") => Some("cargo"),
        "swift" if has("test") => Some("swift"),
        "xcodebuild" if has("test") => Some("xcodebuild"),
        "pytest" => Some("pytest"),
        "python" | "python3" if rest.windows(2).any(|w| w[0] == "-m" && w[1] == "pytest") => Some("pytest"),
        "go" if has("test") => Some("go"),
        "jest" => Some("jest"),
        "vitest" => Some("vitest"),
        "npx" | "pnpm" | "yarn" | "bunx" => rest.iter().find_map(|w| match w.as_str() {
            "jest" => Some("jest"),
            "vitest" => Some("vitest"),
            _ => None,
        }),
        _ => None,
    }
}
