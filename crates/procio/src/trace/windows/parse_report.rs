use read_regular::PathKind;
use std::path::PathBuf;

use super::device_name::is_device;
use super::process_report::ProcessReport;
use super::resolve_against::resolve_against;
use crate::{ReadKind, UnseenWhy};

pub(crate) fn parse_report(text: &str) -> ProcessReport {
    let mut report = ProcessReport::default();
    let mut cwd = None;
    let whole_lines = text.rsplit_once('\n').map_or("", |(lines, _)| lines);
    for line in whole_lines.split('\n') {
        let mut fields = line.split('\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("image"), Some(image), _) => report.image = report.resolve(cwd, image).and_then(|path| report.key(path)),
            (Some("cwd"), Some(folder), _) => cwd = Some(folder),
            (Some(kind @ ("child" | "unseen")), Some(pid), Some(image)) => {
                report.process(kind, pid, cwd, image);
            }
            (Some("named"), Some(thread), path) => {
                if let Some(path) = path.filter(|p| !p.is_empty()).and_then(|p| report.read_path(cwd, p)) {
                    report.named.entry(thread.to_owned()).or_default().insert(path);
                }
            }
            (Some(kind), Some(named), _) => {
                let Some(kind) = read_kind(kind) else { continue };
                if let Some(path) = report.read_path(cwd, named) {
                    report.read.entry(path).and_modify(|k| *k = (*k).max(kind)).or_insert(kind);
                }
            }
            _ => {}
        }
    }
    report
}

impl ProcessReport {
    fn process(&mut self, kind: &str, pid: &str, cwd: Option<&str>, image: &str) {
        let Ok(pid) = pid.parse() else { return };
        let Some(image) = self.resolve(cwd, image) else { return };
        if kind == "unseen" {
            self.unseen.push((pid, image));
        } else if let Some(image) = self.key(image) {
            self.children.push((pid, image));
        }
    }

    fn read_path(&mut self, cwd: Option<&str>, named: &str) -> Option<PathBuf> {
        let device = match named.as_bytes() {
            [letter, b':', ..] if letter.is_ascii_alphabetic() => &named[2..],
            _ => named,
        };
        if is_device(std::path::Path::new(device)) {
            return None;
        }
        let path = self.resolve(cwd, named)?;
        self.key(path)
    }

    fn resolve(&mut self, cwd: Option<&str>, named: &str) -> Option<PathBuf> {
        let path = resolve_against(cwd, named);
        if !path.as_os_str().is_empty() {
            return Some(path);
        }
        if named.is_empty() {
            self.read_loss.get_or_insert(UnseenWhy::ReadLost);
        } else {
            self.read_loss = Some(UnseenWhy::UnknownBase);
        }
        None
    }

    fn key(&mut self, path: PathBuf) -> Option<PathBuf> {
        if !cfg!(windows) || !path.is_absolute() {
            return Some(path);
        }
        match plain_path::key(&path, |e| PathKind::from(e) == PathKind::Absent) {
            Ok(key) => Some(key),
            Err(_) => {
                self.read_loss.get_or_insert(UnseenWhy::ReadLost);
                None
            }
        }
    }
}

fn read_kind(kind: &str) -> Option<ReadKind> {
    match kind {
        "probe" => Some(ReadKind::Probe),
        "list" => Some(ReadKind::List),
        "path" => Some(ReadKind::Open),
        "write" => Some(ReadKind::Write),
        "create" => Some(ReadKind::Create),
        _ => None,
    }
}
