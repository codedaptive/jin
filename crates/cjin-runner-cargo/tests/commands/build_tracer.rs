use cjin_tracer::{Traced, Tracer};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

pub(crate) struct BuildTracer {
    pub(crate) fake: tracer_fake::Fake,
    targets: Mutex<Targets>,
}

#[derive(Default)]
struct Targets {
    paths: BTreeMap<PathBuf, PathBuf>,
    populated: BTreeSet<(PathBuf, PathBuf)>,
}

impl BuildTracer {
    pub(crate) fn new(replies: impl IntoIterator<Item = Traced>) -> Self {
        Self { fake: tracer_fake::Fake::new(replies), targets: Mutex::default() }
    }
}

fn merge_folder(template: &Path, target: &Path) -> std::io::Result<()> {
    let mut existing = Vec::new();
    for entry in fs::read_dir(template)? {
        let entry = entry?;
        let destination = target.join(entry.file_name());
        let metadata = match destination.symlink_metadata() {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if metadata.is_dir() && entry.file_type()?.is_dir() {
            merge_folder(&entry.path(), &destination)?;
        }
        existing.push(entry.file_name().into_string().unwrap());
    }
    let skip = existing.iter().map(String::as_str).collect::<Vec<_>>();
    cjin_runner::clone_folder(template, target, &skip)
}

fn populate(report: &mut Traced, target: &Path, targets: &mut Targets) {
    let Some(line) = report.output.lines().next() else { return };
    let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else { return };
    let Some(binary) = message["executable"].as_str() else { return };
    let template = Path::new(binary).ancestors().nth(2).unwrap();
    let from = plain_path::canonical(template, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let to = plain_path::canonical(target, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    if template != target && from != to && targets.populated.insert((from.clone(), to.clone())) {
        merge_folder(template, target).unwrap();
    }
    targets.paths.insert(template.to_owned(), target.to_owned());
    targets.paths.insert(from, to);
    report.output = report.output.replace(template.to_str().unwrap(), target.to_str().unwrap());
}

impl Tracer for BuildTracer {
    fn trace(&self, program: &OsStr, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration, tools: Option<&Path>) -> Traced {
        let mut report = self.fake.trace(program, args, cwd, keep, env, limit, tools);
        let mut targets = self.targets.lock().unwrap();
        if let Some((_, target)) = env.iter().find(|(key, _)| key == "CARGO_TARGET_DIR") {
            populate(&mut report, Path::new(target), &mut targets);
        }
        let path = |file: PathBuf| {
            if file == Path::new("$LAUNCHED") { return PathBuf::from(program); }
            targets.paths.iter().find_map(|(from, to)| file.strip_prefix(from).ok().map(|rel| to.join(rel))).unwrap_or(file)
        };
        for process in report.processes.values_mut() {
            process.image = path(std::mem::take(&mut process.image));
            process.paths = std::mem::take(&mut process.paths).into_iter().map(|(file, kind)| (path(file), kind)).collect();
        }
        report.reads = report.reads.into_iter().map(path).collect();
        report.created = report.created.into_iter().map(path).collect();
        report.writes = report.writes.into_iter().map(path).collect();
        report.programs = report.programs.into_iter().map(|(file, hash)| (path(file), hash)).collect();
        report
    }
}
