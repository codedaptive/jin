use std::path::Path;

use crate::plain::plain;

pub fn owned_pids(lsof_fields: &str, folder: &Path) -> Vec<i32> {
    if !plain(folder) {
        return Vec::new();
    }
    let mut pid: Option<i32> = None;
    let mut fd = "";
    let mut picked = Vec::new();
    for line in lsof_fields.lines() {
        let (Some(tag), Some(value)) = (line.chars().next(), line.get(1..)) else { continue };
        match tag {
            'p' => {
                pid = value.parse().ok().filter(|&p| p > 1);
                fd = "";
            }
            'f' => fd = value,
            'n' => {
                let name = Path::new(value);
                if let Some(p) = pid.filter(|_| fd == "cwd" && plain(name) && name.starts_with(folder)) {
                    picked.push(p);
                }
            }
            _ => {}
        }
    }
    picked.sort_unstable();
    picked.dedup();
    picked
}
