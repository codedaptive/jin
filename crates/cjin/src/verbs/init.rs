//! `cjin init` (rulings 46, 55, 56 and 62 to 65).
use cjin_config::{config_from_text, template_for, LEVELS_LINE};
use cjin_nodes::Tree;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use cjin_zonemap::{add_paths, draft, placements, proposed_level, report, zone_tables, zones_used, Survey};
use super::init_progress::Progress;
use std::collections::{BTreeMap, BTreeSet};

/// With `--undeclared`, prints only the test files that declare no level, one per line as `<path>\t<line>`, the line
/// in the file's comment form at the level it was measured for (ruling 63): above the zones when it uses another
/// zone's code or lies in no zone, the zone level when it uses two or more source files of its own zone, else the
/// lowest; nothing is written. A test file is one the runners list tests in (ruling 64): a file of product code holding
/// Cargo unit tests only when Ting also lists it as a test file; never a helper, a fixture or a `conftest.py`, and
/// never a file whose comment form Jin does not know (said on standard error). Otherwise: creates a missing `jin.toml`
/// with the levels line and the runner tables it can detect (ruling 71; an existing one's runner tables are never
/// changed); writes
/// `levels = ["zut", "zit", "rit"]` at the top of a `jin.toml` that lists no levels (ruling 63); drafts the zone map
/// when `jin.toml` declares no zone (one zone per build unit, from the runners' own package lists: `cargo metadata`
/// for a cargo runner, its roots read as the packages they hold; for a pytest runner, the repository's top-level
/// Python packages, wherever its tests are; for a swift runner, the targets `Package.swift` declares, a test target
/// being no zone of its own) and appends it to `jin.toml`, replacing the file in one step. In zones drafted now, a test
/// file in no zone measured to use one zone's code has its path, or its whole test target's folder when every file of
/// it goes there, added to that zone; one using several is left outside and proposed above the zones (ruling 56). A
/// map that exists is never changed (ruling 65): the paths to add are printed, one per line. Then, every run, prints
/// the map with every build unit, how far each zone reaches into another (Ting's direct dependents, one question per
/// zone), and the steps that finish the map (ruling 62). Exit 3 with the cause and the fix when `jin.toml` is missing
/// or wrong, a runner's listing fails (its test files are then not known, and are never guessed from their names), or
/// Ting cannot answer; 4 when Jin cannot run.
pub(crate) fn init(args: &[String]) -> i32 {
    match super::init_progress::Progress::around(|progress| run(args, progress)) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(e) if e.starts_with("4:") => {
            eprintln!("cjin: {}", &e[2..]);
            4
        }
        Err(e) => {
            eprintln!("cjin: {}", e.strip_prefix("3:").unwrap_or(&e));
            3
        }
    }
}

fn run(args: &[String], progress: &Progress) -> Result<String, String> {
    let undeclared = match args {
        [] => false,
        [flag] if flag == "--undeclared" => true,
        [arg, ..] => return Err(format!("3:init takes only --undeclared, not {arg}; run cjin init in the repository.")),
    };
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = cjin_repo_git::open_repo(&cwd)?;
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| repo.top.join("jin.toml"), std::path::PathBuf::from);
    let mut done = Vec::new();
    let mut pending: Option<String> = None;
    let mut text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !undeclared => {
            let tables = cjin_config::detected_runners(&repo.top);
            if tables.is_empty() {
                return Err(format!("3:{}: {e}, and no Cargo.toml, Python project file or Package.swift lies at the top of the \
                    repository for cjin init to start it from. Write it with the level words, lowest first, and a [[runner]] per \
                    test runner, then run cjin init again:\n{}", path.display(), template_for(&repo.top)));
            }
            let text = format!("{LEVELS_LINE}\n\n{}\n", tables.join("\n\n"));
            pending = Some(text.clone());
            done.push(format!("There was no jin.toml; cjin init wrote one with the level words and the runners it found at the top of \
                the repository ({} [[runner]] tables, ruling 71). Check their roots: a root is a folder the runner lists tests in.", tables.len()));
            text
        }
        Err(e) => return Err(format!(
            "3:{}: {e}. Write it first with the level words, lowest first, and a [[runner]] per test runner, or run cjin init, \
             which writes it from the runners it finds:\n{}", path.display(), template_for(&repo.top)
        )),
    };
    let mut config = config_from_text(&text, &path).map_err(refusal)?;
    if config.levels.is_empty() {
        if undeclared {
            return Err(format!("3:{} lists no levels; run cjin init first, which writes this line at its top:\n{LEVELS_LINE}", path.display()));
        }
        text = format!("{LEVELS_LINE}\n{text}");
        config = config_from_text(&text, &path).map_err(refusal)?;
        pending = Some(text.clone());
        done.push(format!("jin.toml listed no levels; cjin init wrote {LEVELS_LINE} at its top (ruling 63)."));
    }
    let mut config = crate::context::package_roots(&repo.top, config)?;
    let roots: usize = config.runners.iter().map(|r| r.roots.len()).sum();
    let kinds: BTreeSet<&str> = config.runners.iter().map(|r| r.kind.as_str()).collect();
    let builds: Vec<&str> = kinds.iter().filter_map(|kind| match *kind {
        "cargo" => Some("a Cargo package's test targets are built, untraced"),
        "swift" => Some("a Swift package's tests are built (swift build --build-tests)"),
        "pytest" => Some("pytest collects its tests"),
        _ => None,
    }).collect();
    progress.stage(&format!("reading the build units and listing the tests of {roots} runner roots ({}; nothing else is \
        built).", builds.join("; ")));
    let states = Git.file_states(&repo.top).map_err(|e| format!("4:{e}"))?;
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != "-").map(|(f, _)| f.clone()).collect();
    let mut survey = Survey { files, done, ..Survey::default() };
    let mut units: Vec<(String, String)> = Vec::new();
    let mut test_units: Vec<(String, Vec<String>)> = Vec::new();
    for runner in &config.runners {
        let roots: Vec<String> = runner.roots.iter().map(|r| r.path.clone()).collect();
        match runner.kind.as_str() {
            "cargo" => {
                for (name, folder, deps) in cjin_runner_cargo::packages(&repo.top, &roots).map_err(|e| format!("4:{e}"))? {
                    survey.units.push((folder.clone(), Some(deps)));
                    units.push((name, folder));
                }
            }
            "swift" => {
                let scratch = crate::context::state_folder()?.join(&repo.id).join("swift-init");
                for (name, folder, deps, test) in cjin_runner_swift::units(&repo.top, &roots, runner.program.as_deref(), &scratch).map_err(|e| format!("4:{e}"))? {
                    survey.units.push((folder.clone(), Some(deps.clone())));
                    if !test {
                        units.push((name, folder));
                    } else {
                        survey.names.insert(folder.clone(), name);
                        survey.test_units.insert(folder.clone());
                        test_units.push((folder, deps));
                    }
                }
            }
            "pytest" => {
                for (name, folder) in cjin_runner_pytest::packages(&survey.files) {
                    survey.units.push((folder.clone(), None));
                    units.push((name, folder));
                }
            }
            _ => {}
        }
    }
    survey.units.sort();
    survey.units.dedup_by(|a, b| a.0 == b.0);
    units.sort_by(|a, b| a.1.cmp(&b.1));
    units.dedup_by(|a, b| a.1 == b.1);
    survey.names.extend(units.iter().map(|(name, folder)| (folder.clone(), name.clone())));
    let drafted = config.zones.is_empty();
    if drafted {
        let (zones, left) = draft(&units);
        if zones.is_empty() {
            survey.done.push("jin.toml declares no zone, and the runners' package lists hold no build unit; write the zones by hand.".into());
        } else {
            let written = format!("{}{}", text.trim_end_matches('\n').to_string() + "\n", zone_tables(&zones));
            let parsed = config_from_text(&written, &path).map_err(|e| format!("3:the drafted zones are not valid ({e}); jin.toml is unchanged."))?;
            config.zones = parsed.zones;
            if !undeclared {
                pending = Some(written.clone());
            }
            survey.done.push(format!(
                "jin.toml declared no zone; cjin init wrote {} zones to it, one per build unit (a cargo package as cargo \
                 metadata lists it, a top-level Python package of the repository, a library target Package.swift declares).", zones.len()
            ));
        }
        survey.done.extend(left);
    } else {
        survey.done.push(format!("jin.toml declares {} zones; cjin init never changes a map that exists (ruling 65).", config.zones.len()));
    }
    survey.zones = config.zones.clone();
    let tree = Tree::build(&config.levels, &config.zones, &survey.files);
    let top = tree.root().tier;
    let zone_levels: Vec<String> = config.levels.iter().filter(|l| tree.tier_of(l).is_some_and(|t| t < top)).cloned().collect();
    survey.above = config.levels.iter().filter(|l| tree.tier_of(l) == Some(top)).cloned().collect();
    let ting = CliTing::from_env(&repo.top);
    let mut declared = BTreeMap::new();
    let mut known = BTreeSet::new();
    for file in ting.test_files().map_err(|e| format!("3:{e}"))? {
        known.insert(file.path.clone());
        if let Some(level) = file.level {
            if zone_levels.contains(&level) {
                survey.zone_tests.insert(file.path.clone(), level.clone());
            }
            if survey.above.contains(&level) {
                survey.above_tests.insert(file.path.clone());
            }
            declared.insert(file.path, level);
        }
    }
    let (mut tests, failed, unplaced) = super::init_listed::listed_test_files(&ting, &known, &config)?;
    if !failed.is_empty() {
        return Err(format!(
            "3:{}\nSo the test files of that listing are not known, and cjin init never guesses them from file names (ruling \
             64). Fix what stopped the listing (the lines above say what it was), then run cjin init again.", failed.join("\n")
        ));
    }
    let missing: BTreeSet<String> = tests.iter().filter(|f| !declared.contains_key(*f)).cloned().collect();
    tests.extend(declared.keys().cloned());
    survey.tests = tests.clone();
    let sources = survey.files.len() - tests.len().min(survey.files.len());
    let others: Vec<String> = survey.files.iter().filter(|f| !tests.contains(*f)).cloned().collect();
    let measuring = measure_calls(&survey, &tests);
    let counting = if undeclared { super::init_own::most_calls(&config.zones, &survey.files, &tests, &missing, &others) } else { 0 };
    let ceiling = measuring * if drafted && !undeclared { 2 } else { 1 } + counting;
    progress.limit(ceiling);
    progress.stage(&format!("measuring {} test files against {} zones ({sources} other files) through Ting: {measuring} calls, \
        one per zone. Ting is asked at most {ceiling} times from here on, whatever the number of test files.", tests.len(), survey.zones.len()));
    let indexed = ting.indexed_symbol_files();
    let notes = measure(&ting, &repo.top, &mut survey, &tests, indexed.as_ref(), progress)?;
    let (placed, outside) = placements(&survey, &tests);
    let lowest = zone_levels.first().or(config.levels.first()).cloned().unwrap_or_default();
    let zone_level = zone_levels.last().cloned().unwrap_or_else(|| lowest.clone());
    let above = survey.above.first().cloned().unwrap_or_else(|| zone_level.clone());
    if undeclared {
        let home = |file: &String| -> Option<String> {
            let placed_in = placed.iter().find(|(_, p)| drafted && cjin_cases::path_within(p, file)).map(|(zone, _)| zone.clone());
            placed_in.or_else(|| config.zones.iter().filter(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, file)))
                .map(|z| z.name.clone()).next())
        };
        let homes: BTreeMap<String, String> = missing.iter().filter_map(|f| home(f).map(|z| (f.clone(), z))).collect();
        let mut sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for zone in homes.values().collect::<BTreeSet<_>>() {
            let Some(found) = config.zones.iter().find(|z| &z.name == zone) else { continue };
            let own: Vec<String> = survey.files.iter()
                .filter(|f| !tests.contains(*f) && indexed.as_ref().is_none_or(|idx| idx.contains(*f))
                    && found.paths.iter().any(|p| cjin_cases::path_within(p, f))).cloned().collect();
            sources.insert(zone.clone(), own);
        }
        let placed_files: BTreeSet<&String> = missing.iter().filter(|f| drafted && placed.iter().any(|(_, p)| cjin_cases::path_within(p, f))).collect();
        let counted: BTreeMap<String, String> = homes.iter()
            .filter(|(test, _)| zones_used(&survey, test).len() <= usize::from(placed_files.contains(test)))
            .map(|(t, z)| (t.clone(), z.clone())).collect();
        let seen: BTreeMap<String, BTreeSet<String>> = counted.iter().map(|(test, home)| {
            let used = survey.used.iter().filter(|(zone, users)| *zone != home && users.contains(test)).map(|(z, _)| z.clone()).collect();
            (test.clone(), used)
        }).collect();
        let asking = super::init_own::Asking::new(&counted, &seen, &sources, &others);
        let calls = asking.calls(&sources);
        let max_filters = asking.filters.iter().map(Vec::len).max().unwrap_or(0);
        progress.stage(&format!("counting the files of its own zone each of {} test files uses ({} more use another zone's code \
            and go above the zones): {calls} Ting calls, the zones in {} classes, at most {max_filters} filter{} to a question.", counted.len(),
            homes.len() - counted.len(), asking.classes.len(), if max_filters == 1 { "" } else { "s" }));
        if asking.mixed > 0 {
            eprintln!("cjin init: {} test files share a question with a zone Ting says they use (bound by name only, and ruled out \
                by their package's dependencies), as the zones need more classes than {}: such a use may count as their own, \
                proposing the zone level for a test of one file.", asking.mixed, asking.classes.len());
        }
        survey.own = super::init_own::own_uses(&ting, &counted, &sources, &asking, progress)?;
        let mut lines = String::new();
        let mut unknown = Vec::new();
        let mut gaps = Vec::new();
        for file in &missing {
            if let Some(tests) = unplaced.get(file) {
                let holders: BTreeSet<&Option<String>> = tests.iter().map(|(_, holder)| holder).collect();
                match holders.into_iter().collect::<Vec<_>>().as_slice() {
                    [Some(holder)] if !declared.contains_key(holder) => {
                        if let Some(marker) = cjin_procedure::comment_marker(holder) {
                            let level = proposed_level(&survey, file, placed_files.contains(file), &lowest, &zone_level, &above);
                            lines.push_str(&format!("{holder}\t{marker} codechi:test {level}\n"));
                        }
                    }
                    [Some(_)] => {}
                    _ => gaps.push(unplaced_gap(file, tests)),
                }
                continue;
            }
            let Some(marker) = cjin_procedure::comment_marker(file) else {
                unknown.push(file.clone());
                continue;
            };
            let level = proposed_level(&survey, file, placed_files.contains(file), &lowest, &zone_level, &above);
            lines.push_str(&format!("{file}\t{marker} codechi:test {level}\n"));
        }
        for gap in &gaps {
            eprintln!("cjin init: {gap}");
        }
        if !unknown.is_empty() {
            eprintln!("cjin: {} test files are left out: Jin does not know how a comment is written in them, so it cannot give their \
                line ({}).", unknown.len(), unknown.join(", "));
        }
        if !lines.is_empty() {
            eprintln!("cjin init: put each line {} of its file; Ting does not record one written after code (ruling 84).", cjin_procedure::PLACE);
        }
        return Ok(lines);
    }
    if !placed.is_empty() && !drafted {
        survey.done.push(format!(
            "{} test files sit beside the code and were measured to use only one zone's code. To prove each with that zone, \
             add its path to the zone's paths in jin.toml; cjin init changes nothing. One per line, the zone, a tab, the path:",
            placed.len()
        ));
        for (zone, file) in &placed {
            survey.done.push(format!("  {zone}\t{file}"));
        }
    } else if !placed.is_empty() {
        let now = match &pending {
            Some(text) => text.clone(),
            None => std::fs::read_to_string(&path).map_err(|e| format!("4:{}: {e}", path.display()))?,
        };
        let edited = add_paths(&now, &placed).and_then(|text| config_from_text(&text, &path).ok().map(|config| (text, config)));
        match edited {
            Some((text, edited)) => {
                pending = Some(text);
                config.zones = edited.zones;
                for (zone, file) in &placed {
                    survey.done.push(format!("{file} sits beside the code and was measured to use only zone {zone}'s code; cjin \
                        init added its path to zone {zone}, which it drafted now (ruling 56)."));
                }
                survey.zones = config.zones.clone();
                survey.notes.clear();
                measure(&ting, &repo.top, &mut survey, &tests, indexed.as_ref(), progress)?;
            }
            None => {
                for (zone, file) in &placed {
                    survey.done.push(format!("{file} sits beside the code and uses only zone {zone}'s code; add {file:?} to \
                        zone {zone}'s paths in jin.toml (cjin init could not edit that table)."));
                }
            }
        }
    }
    for (file, zones) in &outside {
        let uses = if zones.is_empty() { "no zone's code that Ting or its package could measure".to_string() } else { format!("zones {}", zones.join(", ")) };
        let declared_as = declared.get(file).map(|l| format!(", declared {l},")).unwrap_or_default();
        survey.done.push(format!("{file}{declared_as} lies in no zone and uses {uses}: it is left outside the zones, a test \
            above them (codechi:test {above})."));
    }
    if !missing.is_empty() {
        survey.done.push(format!("{} test files declare no level; cjin init --undeclared prints each with the line it needs \
            (path, a tab, the line), from what it was measured to use.", missing.len()));
    }
    survey.notes.extend(notes);
    if let Some(text) = &pending {
        replace(&path, text)?;
    }
    Ok(report(&survey))
}

/// The calls `measure` makes: one per zone, more only for a zone whose question names more paths than one call takes.
fn measure_calls(survey: &Survey, tests: &BTreeSet<String>) -> usize {
    let zone_of = |file: &String| survey.zones.iter().any(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, file)));
    let loose: Vec<&String> = tests.iter().filter(|f| !zone_of(f)).collect();
    let zoned: Vec<&String> = survey.files.iter().filter(|f| zone_of(f)).collect();
    let loose_folders = super::init_folders::folders(loose.into_iter(), zoned.into_iter());
    survey.zones.iter().map(|zone| {
        let mut among: Vec<String> = survey.zones.iter().filter(|z| z.name != zone.name).flat_map(|z| z.paths.clone()).collect();
        among.extend(loose_folders.iter().cloned());
        cjin_ting_cli::path_globs(&among).len()
    }).sum()
}

/// Asks Ting, for each zone, which files outside it use its files directly (`survey.used`), among the other zones'
/// paths and the test files in no zone; returns the note on incomplete answers, if any.
fn measure(ting: &CliTing, top: &std::path::Path, survey: &mut Survey, tests: &BTreeSet<String>,
    indexed: Option<&BTreeSet<String>>, progress: &Progress) -> Result<Vec<String>, String> {
    let zone_of = |file: &String| survey.zones.iter().any(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, file)));
    let loose: BTreeSet<String> = tests.iter().filter(|f| !zone_of(f)).cloned().collect();
    let zoned: Vec<&String> = survey.files.iter().filter(|f| zone_of(f)).collect();
    let loose_folders = super::init_folders::folders(loose.iter(), zoned.into_iter());
    let mut jobs: Vec<(usize, Vec<String>, Vec<String>, usize)> = survey.zones.iter().enumerate().map(|(i, zone)| {
        let own: Vec<String> = survey.files.iter()
            .filter(|f| indexed.is_none_or(|idx| idx.contains(*f)) && zone.paths.iter().any(|p| cjin_cases::path_within(p, f)))
            .cloned().collect();
        let mut among: Vec<String> = survey.zones.iter().filter(|z| z.name != zone.name).flat_map(|z| z.paths.clone()).collect();
        among.extend(loose_folders.iter().cloned());
        let calls = cjin_ting_cli::path_globs(&among).len();
        (i, own, among, calls)
    }).collect();
    jobs.sort_by_key(|(_, own, _, _)| std::cmp::Reverse(own.len()));
    let queue = std::sync::Mutex::new(jobs.into_iter());
    let results: std::sync::Mutex<Vec<(usize, cjin_ting::Reach)>> = std::sync::Mutex::new(Vec::new());
    let err: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
    let workers = super::init_own::WORKERS.min(survey.zones.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                if err.lock().unwrap_or_else(|e| e.into_inner()).is_some() { break; }
                let Some((i, own, among, calls)) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                if let Err(e) = progress.allow(calls) {
                    *err.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                    break;
                }
                match ting.dependents(&own, &among) {
                    Ok(reach) => {
                        progress.asked(calls);
                        let stops = reach.stops();
                        if !stops.is_empty() {
                            *err.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!(
                                "3:Ting's answer cannot be used ({}). Run ccting sync {}, then cjin init again.", stops.join("; "), top.display()
                            ));
                            break;
                        }
                        results.lock().unwrap_or_else(|e| e.into_inner()).push((i, reach));
                    }
                    Err(e) => {
                        *err.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!("3:{e}"));
                        break;
                    }
                }
            });
        }
    });
    if let Some(e) = err.into_inner().unwrap_or_else(|e| e.into_inner()) {
        return Err(e);
    }
    let mut kinds = BTreeSet::new();
    let mut used = BTreeMap::new();
    for (i, reach) in results.into_inner().unwrap_or_else(|e| e.into_inner()) {
        let zone = &survey.zones[i];
        let inside = |file: &String| zone.paths.iter().any(|p| cjin_cases::path_within(p, file));
        kinds.extend(reach.notes.iter().map(|note| note.kind.clone()));
        let counts = |f: &String| !inside(f) && (loose.contains(f) || zone_of(f));
        used.insert(zone.name.clone(), reach.tests.into_keys().filter(counts).collect());
    }
    survey.used = used;
    Ok((!kinds.is_empty()).then(|| format!("Ting marks its answers incomplete ({}), so a use it could not bind is missing and \
        one it bound by name only may be counted", kinds.into_iter().collect::<Vec<_>>().join(", "))).into_iter().collect())
}

/// A `jin.toml` that cannot be read, as `init`'s refusal.
fn refusal(e: String) -> String {
    if e.starts_with("3:") { e } else { format!("3:{e}") }
}

/// Replaces the file at `path` with `text` in one step: the text is written beside it and renamed over it, so an
/// interrupted write leaves the old file whole.
fn replace(path: &std::path::Path, text: &str) -> Result<(), String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let beside = path.with_file_name(format!(".{name}.cjin-init-{}", std::process::id()));
    let error = |e: std::io::Error| format!("4:{}: {e}", path.display());
    std::fs::write(&beside, text).map_err(error)?;
    std::fs::rename(&beside, path).map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        error(e)
    })
}

/// What `init --undeclared` says of the test target `folder` whose `tests` Ting could not place in a file, when no one
/// source of it is left to declare (ruling 89): they are left out until Ting's index places them, and the Ting command
/// that shows the gap.
fn unplaced_gap(folder: &str, tests: &[(String, Option<String>)]) -> String {
    let name = tests.first().map(|(id, _)| id.rsplit(['/', '.']).next().unwrap_or(id).split('(').next().unwrap_or_default().to_string()).unwrap_or_default();
    format!(
        "{} tests of the test target {folder} are left out until Ting's index places them: Ting could not place them in a \
         file, and the build leaves more than one of the target's files that may hold them, so Jin cannot give the line \
         to add. `ccting grep {name} --in {} -p .` shows what Ting's index holds for the first of them ({}); once it \
         names the file, run cjin init --undeclared again.",
        tests.len(), folder.trim_end_matches('/'), tests.first().map(|(id, _)| id.as_str()).unwrap_or_default()
    )
}
