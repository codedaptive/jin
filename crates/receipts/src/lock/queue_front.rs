use std::fs;
use std::io;
use std::path::Path;

use crate::process::{process_alive, process_started};

pub(crate) fn queue_front(dir: &Path, ours: &Path) -> io::Result<bool> {
    let mut records = fs::read_dir(dir)?.map(|entry| entry.map(|e| e.path())).collect::<io::Result<Vec<_>>>()?;
    records.sort_unstable();
    for path in records {
        if path.as_path() >= ours {
            break;
        }
        if live(&path)? {
            return Ok(false);
        }
        if let Err(error) = fs::remove_file(path) {
            if error.kind() != io::ErrorKind::NotFound {
                return Err(error);
            }
        }
    }
    Ok(true)
}

fn live(path: &Path) -> io::Result<bool> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let mut fields = text.split_whitespace();
    let named_pid = path.file_name().and_then(|s| s.to_str()).and_then(|s| s.split('-').nth(1));
    let Some(pid) = fields.next().or(named_pid).and_then(|s| s.parse().ok()) else {
        return Ok(false);
    };
    if !process_alive(pid) {
        return Ok(false);
    }
    let recorded = fields.next().and_then(|s| s.parse::<u64>().ok());
    Ok(recorded.zip(process_started(pid)).is_none_or(|(then, now)| then == now))
}
