use read_regular::PathKind;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::device_name::is_device;
use super::process_report::ProcessReport;
use super::resolve_against::resolve_against;
use crate::{ReadKind, UnseenWhy};

type Key = fn(&Path, fn(&std::io::Error) -> bool) -> (PathBuf, bool);

pub(crate) fn parse_report(text: &str, key: Key) -> ProcessReport {
    let mut report = ProcessReport::default();
    let mut cwd = None;
    let whole_lines = text.rsplit_once('\n').map_or("", |(lines, _)| lines);
    for line in whole_lines.split('\n') {
        let mut fields = line.split('\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("image"), Some(image), _) => {
                report.image = report.resolve(cwd, image).map(|path| tracked_key(path, key, &mut report.unresolved));
            }
            (Some("cwd"), Some(folder), _) => cwd = Some(folder),
            (Some(kind @ ("child" | "unseen")), Some(pid), Some(image)) => {
                report.process(kind, pid, cwd, image, key);
            }
            (Some("remove"), Some(path), None) => report.change(cwd, path, None, key),
            (Some("rename"), Some(from), Some(to)) => report.change(cwd, from, Some(to), key),
            (Some("named"), Some(thread), Some(path)) => report.named_read(cwd, thread, path, key),
            (Some(kind), Some(named), _) => report.access(cwd, kind, named, key),
            _ => {}
        }
    }
    for path in &report.unresolved {
        report.read.entry(path.clone()).or_insert(ReadKind::Open);
    }
    report
}

impl ProcessReport {
    fn process(&mut self, kind: &str, pid: &str, cwd: Option<&str>, image: &str, key: Key) {
        let Ok(pid) = pid.parse() else { return };
        let Some(image) = self.resolve(cwd, image) else { return };
        if kind == "unseen" {
            self.unseen.push((pid, image));
        } else {
            self.children.push((pid, tracked_key(image, key, &mut self.unresolved)));
        }
    }

    fn named_read(&mut self, cwd: Option<&str>, thread: &str, name: &str, key: Key) {
        if name.is_empty() {
            return;
        }
        if let Some(path) = self.read_path(cwd, name, key) {
            self.named.entry(thread.to_owned()).or_default().insert(path);
        }
    }

    fn access(&mut self, cwd: Option<&str>, kind: &str, named: &str, key: Key) {
        let kind = match kind {
            "probe" => ReadKind::Probe,
            "list" => ReadKind::List,
            "path" => ReadKind::Open,
            "write" => ReadKind::Write,
            "create" => ReadKind::Create,
            _ => return,
        };
        let Some(path) = self.read_path(cwd, named, key) else { return };
        self.read.entry(path).and_modify(|k| *k = (*k).max(kind)).or_insert(kind);
    }

    fn read_path(&mut self, cwd: Option<&str>, named: &str, key: Key) -> Option<PathBuf> {
        let device = match named.as_bytes() {
            [letter, b':', ..] if letter.is_ascii_alphabetic() => &named[2..],
            _ => named,
        };
        if is_device(Path::new(device)) {
            return None;
        }
        let path = self.resolve(cwd, named)?;
        Some(tracked_key(path, key, &mut self.unresolved))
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

    fn change(&mut self, cwd: Option<&str>, from: &str, to: Option<&str>, key: Key) {
        if from.is_empty() || to == Some("") {
            return;
        }
        if let Some(to) = to {
            let Some(from) = self.rename_side(cwd, from) else { return };
            let Some(to) = self.rename_side(cwd, to) else { return };
            self.renamed.insert(
                tracked_rename(to, key, &mut self.unresolved_rename_to),
                tracked_rename(from, key, &mut self.unresolved_rename_from),
            );
        } else if let Some(from) = self.resolve(cwd, from) {
            self.removed.insert(tracked_key(from, key, &mut self.unresolved_removed));
        }
    }

    fn rename_side(&mut self, cwd: Option<&str>, named: &str) -> Option<PathBuf> {
        let path = Path::new(named);
        if has_native_device_prefix(path) {
            return Some(plain_path::plain(path));
        }
        self.resolve(cwd, named)
    }
}

fn tracked_rename(path: PathBuf, key: Key, unresolved: &mut BTreeSet<PathBuf>) -> PathBuf {
    if !has_native_device_prefix(&path) {
        return tracked_key(path, key, unresolved);
    }
    unresolved.insert(path.clone());
    path
}

fn has_native_device_prefix(path: &Path) -> bool {
    const PREFIX: &[u8] = br"\Device\";
    path.as_os_str().as_encoded_bytes().get(..PREFIX.len()).is_some_and(|lead| lead.eq_ignore_ascii_case(PREFIX))
}

fn tracked_key(path: PathBuf, key: Key, unresolved: &mut BTreeSet<PathBuf>) -> PathBuf {
    let (path, partial) = key_form(path, key);
    if partial {
        unresolved.insert(path.clone());
    }
    path
}

fn key_form(path: PathBuf, key: Key) -> (PathBuf, bool) {
    match path.as_os_str().as_encoded_bytes() {
        [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic() => {}
        [b'\\', b'\\', ..] | [b'/', b'/', ..] | [b'\\', b'?', b'?', b'\\', ..] => {}
        _ => return (path, false),
    }
    key(&path, |e| PathKind::from(e) == PathKind::Absent)
}
