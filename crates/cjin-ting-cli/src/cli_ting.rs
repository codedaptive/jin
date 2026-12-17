use crate::{parse_reach, parse_tests};
use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
use std::path::PathBuf;

/// A Ting executable, the repository it answers for, and the invocation's deadline, past which no call runs.
pub struct CliTing {
    pub(crate) program: PathBuf,
    pub(crate) top: PathBuf,
    pub(crate) deadline: Option<std::time::Instant>,
    pub(crate) fresh_ok: std::sync::atomic::AtomicBool,
}

impl Ting for CliTing {
    /// `ccting checkpoint --json <top>`: exit 0 with `fresh: true` passes; exit 3 or `fresh: false` / `pending > 0`
    /// reports Ting's staleness reason (ruling 27). Exit 2 (unsupported by older Ting or stand-in scripts) is ignored.
    fn check_fresh(&self) -> Result<(), TingError> {
        if self.fresh_ok.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(());
        }
        let top = self.top.to_string_lossy().into_owned();
        let (status, stdout, stderr) = self.call(&["checkpoint", "--json", &top], None)?;
        if stderr.contains("Ting not initialized in ") {
            return Err(TingError::NoIndex(self.top.clone()));
        }
        if status.code() == Some(2) {
            self.fresh_ok.store(true, std::sync::atomic::Ordering::Relaxed);
            return Ok(());
        }
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&stdout) {
            let fresh = value.get("fresh").and_then(|v| v.as_bool()).unwrap_or(status.success());
            let pending = value.get("pending").and_then(|v| v.as_u64()).unwrap_or(0);
            if !fresh || pending > 0 {
                let mut reasons: Vec<String> = value["completeness"]["reasons"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|r| {
                        let kind = r.get("kind")?.as_str()?;
                        let detail = r.get("detail").and_then(|d| d.as_str()).unwrap_or_default();
                        Some(if detail.is_empty() { kind.to_string() } else { format!("{kind}: {detail}") })
                    })
                    .collect();
                if reasons.is_empty() {
                    let detail = match pending {
                        0 => "Ting's index has not caught up with the working tree".to_string(),
                        1 => "1 file pending in Ting's index".to_string(),
                        n => format!("{n} files pending in Ting's index"),
                    };
                    reasons.push(format!("stale: {detail}"));
                }
                return Err(TingError::Other(reasons.join("; ")));
            }
            self.fresh_ok.store(true, std::sync::atomic::Ordering::Relaxed);
            return Ok(());
        }
        if !status.success() {
            return Err(TingError::Other(format!("{status}: {}", stderr.trim())));
        }
        self.fresh_ok.store(true, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        let output = self.run(&["--version"], None)?;
        let version = output.split_whitespace().next().unwrap_or_default();
        let number = version.split('.').map(str::parse::<u32>).collect::<Result<Vec<_>, _>>().ok().filter(|n| n.len() == 3);
        let Some(number) = number else {
            return Err(TingError::Other(format!("cannot read a version from ccting --version: {:?}", output.trim())));
        };
        if number < vec![1, 0, 1] {
            return Err(TingError::TooOld(version.into()));
        }
        parse_tests(&self.run(&["tests", "--json", "-p"], None)?)
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        if changed.is_empty() {
            return Ok(Reach::default());
        }
        parse_reach(&self.run(&["affected", "--json", "--depth", "2147483647", "-p"], Some(changed))?)
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }

    /// `ccting query <name> --json`, keeping the functions and methods named exactly `name`.
    fn declared(&self, name: &str) -> Result<Vec<Declaration>, TingError> {
        crate::parse_query::parse_query(&self.run(&["query", name, "--json", "--limit", "500", "-p"], None)?, name)
    }

    /// `ccting grep` for the lines declaring any of `names` (`fn` or `func`, then the name), many names to a question
    /// and a question split again when Ting says its answer was cut short; each hit is placed by its file and by the
    /// symbol it opens (`Owner.name` becomes `Owner::name`).
    fn declared_all(&self, names: &[String], under: &str) -> Result<std::collections::BTreeMap<String, Vec<Declaration>>, TingError> {
        self.grep_names(names, under, r"\b(fn|func)\s+", true)
    }

    /// `ccting grep` for the files under `under` in which each of `names` is written as a whole word.
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<std::collections::BTreeMap<String, Vec<String>>, TingError> {
        let found = self.grep_names(names, under, r"\b", false)?;
        Ok(found.into_iter().map(|(name, at)| (name, at.into_iter().map(|d| d.path).collect())).collect())
    }

    /// `ccting affected --depth 1` from `files`, counting as found only the files under `among` (globs from the
    /// project's root, as few calls as keep each glob under `GLOB_BYTES`): a found file ends the walk, and depth 1 keeps
    /// to direct users. Ting's note that depth 1 cut the walk short is that choice, not a gap, and is dropped.
    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        if files.is_empty() || among.is_empty() {
            return Ok(Reach::default());
        }
        let mut reach = Reach::default();
        for glob in path_globs(among) {
            let found = parse_reach(&self.run(&["affected", "--json", "--depth", "1", "--filter", &glob, "-p"], Some(files))?)?;
            reach.tests.extend(found.tests);
            reach.uncertain.extend(found.uncertain);
            reach.notes.extend(found.notes.into_iter().filter(|note| !(note.kind == "cut-short" && note.detail.contains("depth"))));
            reach.stale.extend(found.stale);
        }
        reach.stale.sort();
        reach.stale.dedup();
        reach.complete = reach.notes.is_empty();
        Ok(reach)
    }
}

/// The most names one grep question is given: Ting shows 300 hits to an answer, and a name is most often declared
/// once or twice.
const NAMES_AT_ONCE: usize = 100;

/// The longest list of names one grep pattern is given.
const PATTERN_BYTES: usize = 16 * 1024;

/// `name` with every character a regular expression gives a meaning escaped.
fn escape(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c.to_string() } else { format!("\\{c}") }).collect()
}

/// The longest glob one call is given: one argument stays well under every platform's limit on it.
const GLOB_BYTES: usize = 64 * 1024;

/// `among` as globs (`/{a,a/**,b,b/**}`), each under `GLOB_BYTES` unless one path alone is longer: one call of
/// `dependents` each.
pub fn path_globs(among: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    let mut size = 0;
    for path in among {
        let part = format!("{path},{path}/**");
        if !parts.is_empty() && size + part.len() + 1 > GLOB_BYTES {
            out.push(format!("/{{{}}}", parts.join(",")));
            parts.clear();
            size = 0;
        }
        size += part.len() + 1;
        parts.push(part);
    }
    if !parts.is_empty() {
        out.push(format!("/{{{}}}", parts.join(",")));
    }
    out
}

impl CliTing {
    /// The hits of `ccting grep` for any of `names` after `before` (a pattern), many names to a question and a question
    /// split again when Ting says its answer was cut short: with `declares`, each name a line declares (`fn`, `func`)
    /// with its file and qualified name; otherwise each name written on a line, with its file.
    fn grep_names(&self, names: &[String], under: &str, before: &str, declares: bool)
        -> Result<std::collections::BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut out: std::collections::BTreeMap<String, Vec<Declaration>> = names.iter().map(|n| (n.clone(), Vec::new())).collect();
        let mut todo: Vec<Vec<String>> = Vec::new();
        let mut batch: Vec<String> = Vec::new();
        let mut size = 0;
        let mut wanted: Vec<&String> = names.iter().collect();
        wanted.sort();
        wanted.dedup();
        for name in wanted {
            if !batch.is_empty() && (size + name.len() > PATTERN_BYTES || batch.len() == NAMES_AT_ONCE) {
                todo.push(std::mem::take(&mut batch));
                size = 0;
            }
            size += name.len() + 1;
            batch.push(name.clone());
        }
        if !batch.is_empty() {
            todo.push(batch);
        }
        while !todo.is_empty() {
            let wave = std::mem::take(&mut todo);
            let run_one = |batch: Vec<String>| {
                let pattern = format!(r"{before}({})\b", batch.iter().map(|n| escape(n)).collect::<Vec<_>>().join("|"));
                let mut args = vec!["grep", "--json", pattern.as_str()];
                if !under.is_empty() {
                    args.extend(["--in", under]);
                }
                args.push("-p");
                let answer = crate::parse_grep::parse_grep(&self.run(&args, None)?, if declares { None } else { Some(&batch) })?;
                Ok::<_, TingError>((batch, answer))
            };
            let results = if wave.len() <= 1 {
                wave.into_iter().map(run_one).collect::<Vec<_>>()
            } else {
                let workers = 4.min(wave.len());
                let queue = std::sync::Mutex::new(wave.into_iter());
                let collected = std::sync::Mutex::new(Vec::new());
                std::thread::scope(|scope| {
                    for _ in 0..workers {
                        scope.spawn(|| loop {
                            let Some(batch) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                            let res = run_one(batch);
                            let failed = res.is_err();
                            collected.lock().unwrap_or_else(|e| e.into_inner()).push(res);
                            if failed { break; }
                        });
                    }
                });
                collected.into_inner().unwrap_or_else(|e| e.into_inner())
            };
            for res in results {
                let (batch, answer) = res?;
                if answer.truncated && batch.len() > 1 {
                    let (first, second) = batch.split_at(batch.len() / 2);
                    todo.push(first.to_vec());
                    todo.push(second.to_vec());
                    continue;
                }
                if answer.truncated && declares {
                    return Err(TingError::Other(format!("ccting grep cut its answer short for the declarations of {}", batch[0])));
                }
                for (name, found) in answer.found {
                    if let Some(list) = out.get_mut(&name) {
                        list.push(found);
                    }
                }
            }
        }
        for list in out.values_mut() {
            list.sort_by(|a, b| (&a.path, &a.qualified).cmp(&(&b.path, &b.qualified)));
            list.dedup();
        }
        Ok(out)
    }
}
