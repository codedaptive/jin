// codechi:test rit
//! A stand-in `swift` driver for the Swift runner: it answers `package describe` and `dump-package` for each package
//! folder from the JSON it is given, builds nothing, lists the ids it is given and runs a test as a shell script says,
//! so a case meets one SwiftPM answer exactly and quickly. Every call is logged with the folder it ran in.
use super::*;
use std::fs;
use std::path::{Path, PathBuf};

/// A package the stand-in describes: its folder (relative to the top), what `swift package describe --type json`
/// prints for it, and what `swift package dump-package` prints; None for a package SwiftPM cannot read.
pub(super) struct Answer<'a> {
    pub root: &'a str,
    pub described: Option<String>,
    pub dumped: Option<String>,
}

pub(super) fn driver(top: &Path, answers: &[Answer], list: &str, run: &str) -> (String, PathBuf) {
    let dir = top.join("fake-swift");
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("calls.log");
    let mut cases = String::new();
    for (n, answer) in answers.iter().enumerate() {
        let folder = top.join(answer.root);
        let mut arms = String::new();
        for (word, text) in [("describe", &answer.described), ("dump-package", &answer.dumped)] {
            let body = match text {
                Some(text) => {
                    let file = dir.join(format!("{n}-{word}.json"));
                    fs::write(&file, text).unwrap();
                    format!("cat '{}'", file.display())
                }
                None => "echo \"error: the package at '$PWD' cannot be accessed\" >&2; exit 1".into(),
            };
            arms.push_str(&format!("      *\" {word}\"*) {body} ;;\n"));
        }
        cases.push_str(&format!("  '{}') case \" $*\" in\n{arms}    esac ;;\n", folder.display()));
    }
    fs::write(dir.join("version"), "Apple Swift version 6.0.3 (stand-in)\n").unwrap();
    fs::write(dir.join("list"), list).unwrap();
    fs::write(dir.join("run.sh"), run).unwrap();
    let script = format!(
        "#!/bin/sh\necho \"$PWD $*\" >> '{log}'\ncase \"$1 $2\" in\n  '--version ') [ -f '{version}' ] || {{ echo 'missing toolchain' >&2; exit 1; }}; cat '{version}'; exit 0 ;;\n  \
         'test list') [ -f '{list_script}' ] && . '{list_script}'; cat '{list}'; exit 0 ;;\n  'test '*) . '{run}' ;;\n  \
         'build '*) [ -f '{build}' ] && . '{build}'; exit 0 ;;\nesac\ncase \"$PWD\" in\n{cases}  *) echo \"error: no package at $PWD\" >&2; exit 1 ;;\nesac\n",
        version = dir.join("version").display(), build = dir.join("build.sh").display(), list_script = dir.join("list.sh").display(),
        log = log.display(), list = dir.join("list").display(), run = dir.join("run.sh").display(),
    );
    let program = dir.join("swift");
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    (program.to_string_lossy().into_owned(), log)
}

/// Writes each of `files` (path and text) under `top`, and returns them as the files git can see.
pub(super) fn tree(top: &Path, files: &[(&str, &str)]) -> std::collections::BTreeSet<String> {
    for (file, text) in files {
        fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
        fs::write(top.join(file), text).unwrap();
    }
    files.iter().map(|(f, _)| f.to_string()).collect()
}

/// A Swift runner `r` over `roots`, driven by `program`, as the case under `top` needs it.
pub(super) fn config(roots: &[&str], program: &str) -> (RunnerConfig, JinConfig) {
    let runner = RunnerConfig { name: "r".into(), kind: "swift".into(), roots: roots.iter().map(|r| (*r).into()).collect(), program: Some(program.into()) };
    let jin = JinConfig { runners: vec![runner.clone()], ..Default::default() };
    (runner, jin)
}
