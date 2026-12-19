use crate::git_bytes::git_bytes;
use std::path::Path;

pub fn git_records(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let what = crate::masked_urls::masked_urls(&format!("git {}", args.join(" ")));
    let output = git_bytes(dir, args, &what)?;
    let text = String::from_utf8(output).map_err(|e| format!("{what}: a path is not UTF-8 ({e})"))?;
    Ok(text.split('\0').filter(|record| !record.is_empty()).map(str::to_string).collect())
}
