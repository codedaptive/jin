use cjin_tracer::{Traced, Tracer};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

pub(crate) struct BuildTracer {
    pub(crate) fake: tracer_fake::Fake,
    targets: Mutex<BTreeMap<PathBuf, PathBuf>>,
}

impl BuildTracer {
    pub(crate) fn new(replies: impl IntoIterator<Item = Traced>) -> Self {
        Self { fake: tracer_fake::Fake::new(replies), targets: Mutex::default() }
    }
}

fn populate(report: &mut Traced, target: &Path, targets: &mut BTreeMap<PathBuf, PathBuf>) {
    let Some(line) = report.output.lines().next() else { return };
    let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else { return };
    let Some(binary) = message["executable"].as_str() else { return };
    let template = Path::new(binary).ancestors().nth(2).unwrap();
    if targets.get(template).is_none_or(|dir| dir != target) {
        cjin_runner::clone_folder(template, target, &[]).unwrap();
        targets.insert(template.to_owned(), target.to_owned());
        targets.insert(template.canonicalize().unwrap(), target.canonicalize().unwrap());
    }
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
            targets.iter().find_map(|(from, to)| file.strip_prefix(from).ok().map(|rel| to.join(rel))).unwrap_or(file)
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
