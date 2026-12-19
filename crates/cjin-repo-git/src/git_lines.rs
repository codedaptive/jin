use crate::git_bytes::git_bytes;
use std::path::Path;

pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let what = crate::masked_urls::masked_urls(&format!("git {}", args.join(" ")));
    let output = git_bytes(dir, args, &what)?;
    Ok(String::from_utf8_lossy(&output).lines().map(str::to_string).collect())
}
