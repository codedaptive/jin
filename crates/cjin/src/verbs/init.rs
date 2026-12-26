use crate::internal_path::INTERNAL_PATH;
use crate::tool_fault::tool_fault;
use cjin_config::{config_from_text, template_for, LEVELS_LINE};
use cjin_nodes::Tree;
use cjin_procedure::Declared;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_runner::RunFault;
use cjin_ting_cli::CliTing;
use cjin_zonemap::{add_paths, draft, placements, proposed_level, report, zone_tables, zones_used, Survey};
use super::init_ceiling::ceiling;
use super::init_measure::measure;
use super::init_progress::Progress;
use super::ting_fault::TingFault;
use super::zone_code::zone_code;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn init(args: &[String]) -> i32 {
    match super::init_progress::Progress::around(|progress| run(args, progress)) {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::init_exit::init_exit(&e),
    }
}

fn run(args: &[String], progress: &Progress) -> Result<String, RunFault> {
    let undeclared = match args {
        [] => false,
        [flag] if flag == "--undeclared" => true,
        [arg, ..] => return Err(tool_fault("usage", "cjin init --help", &format!("init takes only --undeclared, not {arg}; run cjin init in the repository.")).into()),
    };
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = cjin_repo_git::open_repo(&cwd)?;
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| repo.top.join("jin.toml"), std::path::PathBuf::from);
    let mut done = Vec::new();
    let mut pending: Option<String> = None;
    let mut text = match crate::context::config_text(&path)? {
        Some(text) => text,
        None if !undeclared => {
            let tables = cjin_config::detected_runners(&repo.top);
            if tables.is_empty() {
                return Err(tool_fault("internal", INTERNAL_PATH, &format!("{}: it is not there, and no Cargo.toml, Python project file or Package.swift lies at the top of the \
                    repository for cjin init to start it from. Write it with the level words, lowest first, and a [[runner]] per \
                    test runner, then run cjin init again:\n{}", path.display(), template_for(&repo.top))).into());
            }
            let text = format!("{LEVELS_LINE}\n\n{}\n", tables.join("\n\n"));
            pending = Some(text.clone());
            done.push(format!("There was no jin.toml; cjin init wrote one with the level words and the runners it found at the top of \
                the repository ({} [[runner]] tables, ruling 71). Check their roots: a root is a folder the runner lists tests in.", tables.len()));
            text
        }
        None => return Err(tool_fault("internal", INTERNAL_PATH, &format!(
            "{}: it is not there. Write it first with the level words, lowest first, and a [[runner]] per test runner, or run cjin init, \
             which writes it from the runners it finds:\n{}", path.display(), template_for(&repo.top)
        )).into()),
    };
    let mut config = config_from_text(&text, &path).map_err(crate::context::config_fault)?;
    if undeclared {
        crate::context::default_levels(&mut config, &path);
    } else if config.levels.is_empty() {
        text = format!("{LEVELS_LINE}\n{text}");
        config = config_from_text(&text, &path).map_err(crate::context::config_fault)?;
        pending = Some(text.clone());
        done.push(format!("jin.toml listed no levels; cjin init wrote {LEVELS_LINE} at its top (ruling 63)."));
    }
    cjin_runner::set_limits(config.limits.test, config.limits.build);
    let (kept, left_out, lines) = super::init_left_out::init_left_out(&Git, &repo.top, &config.runners)?;
    config.runners = kept;
    for line in lines {
        eprintln!("cjin init: {line}");
    }
    let (mut config, failed_roots) = crate::context::package_roots(&Git, &repo.top, config)?;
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
    let tagged = |error: RunFault| match error {
        RunFault::Failed(text) if !text.starts_with("1:") && !text.starts_with("4:") => RunFault::Failed(format!("4:{text}")),
        other => other,
    };
    let states = Git.file_states(&repo.top).map_err(cjin_procedure::git_fault)?;
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != "-").map(|(f, _)| f.clone()).collect();
    let mut survey = Survey { files, done, ..Survey::default() };
    let mut units: Vec<(String, String)> = Vec::new();
    let mut test_units: Vec<(String, Vec<String>)> = Vec::new();
    for runner in &config.runners {
        let roots: Vec<String> = runner.roots.iter().map(|r| r.path.clone()).collect();
        match runner.kind.as_str() {
            "cargo" => {
                for (name, folder, deps) in cjin_runner_cargo::packages(&repo.top, &roots).map_err(tagged)? {
                    survey.units.push((folder.clone(), Some(deps)));
                    units.push((name, folder));
                }
            }
            "swift" => {
                let state_folder = crate::context::state_folder()?;
                let scratch = state_folder.join(crate::context::repo_name(&state_folder, &repo.id)).join("swift-init");
                for (name, folder, deps, test) in cjin_runner_swift::units(&repo.top, &roots, runner.program.as_deref(), &scratch).map_err(tagged)? {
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
            let parsed = config_from_text(&written, &path).map_err(|e| tool_fault("internal", INTERNAL_PATH,
                &format!("the drafted zones are not valid ({e}); jin.toml is unchanged.")))?;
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
    let command = if undeclared { "cjin init --undeclared" } else { "cjin init" };
    let fault = TingFault { top: &repo.top, command, left_out: &left_out };
    let ting = CliTing::from_env(&repo.top);
    let mut known = super::init_known::init_known(&ting, &fault, std::time::Instant::now() + std::time::Duration::from_secs(30))?;
    let (listed, feedback) = super::init_listed::listed_test_files(&ting, &known, (config.clone(), failed_roots));
    super::init_feedback::init_feedback(&feedback);
    let (mut tests, failed, unplaced, held) = listed?;
    if !failed.is_empty() {
        return Err(tool_fault("listing-incomplete",
            "cjin init once the runner lists its tests whole, or the declarations written by hand", &format!(
            "{}\nSo the test files of that listing are not known, and cjin init never guesses them from file names (ruling \
             64). Fix what stopped the listing (the lines above say what it was), then run cjin init again.", failed.join("\n")
        )).into());
    }
    known.extend(tests.iter().cloned());
    let mut declared = BTreeMap::new();
    let mut unlisted = BTreeSet::new();
    let held_by = |file: &String| -> BTreeSet<String> {
        let mut ids = held.get(file).cloned().unwrap_or_default();
        ids.extend(unplaced.values().flatten().filter(|(_, h)| h.as_ref() == Some(file)).map(|(id, _)| id.clone()));
        ids
    };
    let (declarations, unreadable) = super::declared_now::declared_now(&repo.top, &known, &config.levels)?;
    for file in &unreadable {
        eprintln!("cjin init: {}", super::unreadable_line::unreadable_line(file, &held_by(file)));
    }
    for (file, declaration) in declarations {
        match declaration {
            Declared::Listed(level) => {
                if zone_levels.contains(&level) {
                    survey.zone_tests.insert(file.clone(), level.clone());
                }
                if survey.above.contains(&level) {
                    survey.above_tests.insert(file.clone());
                }
                declared.insert(file, level);
            }
            Declared::Unlisted(word) => {
                eprintln!("cjin init: {}", super::unlisted_line::unlisted_line(&file, &word, &config.levels));
                unlisted.insert(file);
            }
            Declared::Undeclared => {}
        }
    }
    let needs_line = |file: &String| !declared.contains_key(file) && !unlisted.contains(file) && !unreadable.contains(file);
    let missing: BTreeSet<String> = tests.iter().filter(|f| needs_line(f)).cloned().collect();
    let (holder_levels, unreadable_holders) = super::holder_levels::holder_levels(&repo.top, &unplaced, &known, &config.levels)?;
    for holder in &unreadable_holders {
        eprintln!("cjin init: {}", super::unreadable_line::unreadable_line(holder, &held_by(holder)));
    }
    for (holder, declaration) in &holder_levels {
        if let Declared::Unlisted(word) = declaration {
            eprintln!("cjin init: {}", super::unlisted_line::unlisted_line(holder, word, &config.levels));
        }
    }
    let holder_needs_line = |holder: &String| needs_line(holder) && !unreadable_holders.contains(holder)
        && !matches!(holder_levels.get(holder), Some(Declared::Listed(_) | Declared::Unlisted(_)));
    tests.extend(declared.keys().cloned());
    survey.tests = tests.clone();
    let sources = survey.files.len() - tests.len().min(survey.files.len());
    let others: Vec<String> = survey.files.iter().filter(|f| !tests.contains(*f)).cloned().collect();
    let questions = super::init_questions::questions(&survey, &tests);
    progress.stage(&format!("measuring {} test files against {} zones ({sources} other files) through Ting, one question per zone: \
        Ting is asked at most {} times in this pass. A second pass follows only when init places test files in zones it drafts now, \
        and says its own most.", tests.len(), survey.zones.len(), ceiling(&questions)));
    let notes = measure(&ting, &fault, &mut survey, &tests, &questions, progress)?;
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
            sources.insert(zone.clone(), zone_code(&found.paths, &survey.files, &tests));
        }
        let placed_files: BTreeSet<&String> = missing.iter().filter(|f| drafted && placed.iter().any(|(_, p)| cjin_cases::path_within(p, f))).collect();
        let counted: BTreeMap<String, String> = homes.iter()
            .filter(|(test, _)| zones_used(&survey, test).len() <= usize::from(placed_files.contains(test)))
            .map(|(t, z)| (t.clone(), z.clone())).collect();
        let seen: BTreeMap<String, BTreeSet<String>> = counted.iter().map(|(test, home)| {
            let used = survey.used.iter().filter(|(zone, users)| *zone != home && users.contains(test)).map(|(z, _)| z.clone()).collect();
            (test.clone(), used)
        }).collect();
        let asking = super::init_own::Asking::new(&counted, &seen, &others);
        let calls = asking.calls(&sources);
        progress.stage(&format!("counting the files of its own zone each of {} test files uses ({} more use another zone's code \
            and go above the zones): the zones in {} classes, {} filter{} to a question. Ting is asked at most {calls} times in this pass.", counted.len(),
            homes.len() - counted.len(), asking.classes.len(), asking.filters.len(), if asking.filters.len() == 1 { "" } else { "s" }));
        if asking.mixed > 0 {
            eprintln!("cjin init: {} test files share a question with a zone Ting says they use (ruled out \
                by their package's dependencies), as the zones need more classes than {}: such a use may count as their own, \
                proposing the zone level for a test of one file.", asking.mixed, asking.classes.len());
        }
        survey.own = super::own_uses::own_uses(&ting, &fault, &counted, &sources, &asking, progress)?;
        let mut lines = String::new();
        let mut unknown = Vec::new();
        let mut gaps = Vec::new();
        for file in &missing {
            if let Some(tests) = unplaced.get(file) {
                if !super::needs_declaring::needs_declaring(file, &unplaced, &holder_needs_line) {
                    continue;
                }
                match super::sole_holder::sole_holder(tests) {
                    Some(holder) => {
                        if let Some(marker) = cjin_procedure::comment_marker(holder) {
                            let level = proposed_level(&survey, file, placed_files.contains(file), &lowest, &zone_level, &above);
                            lines.push_str(&format!("{holder}\t{marker} codechi:test {level}\n"));
                        }
                    }
                    None => gaps.push(super::unplaced_gap::unplaced_gap(file, tests)),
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
            eprintln!("cjin init: put each line {} of its file; a line written after code is not read as a declaration, so its file runs at every level its place allows.", cjin_procedure::PLACE);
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
            None => crate::context::config_text(&path)?.ok_or_else(|| format!("4:{}: it is not there", path.display()))?,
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
                let more = super::init_added::added(&questions, &placed);
                let again: Vec<_> = questions.iter().chain(&more).cloned().collect();
                progress.stage(&format!("measuring again with the test files placed in the zones drafted now: the first pass's {} \
                    questions and {} more for the folders placement added. Ting is asked at most {} times in this pass.",
                    questions.len(), more.len(), ceiling(&again)));
                measure(&ting, &fault, &mut survey, &tests, &again, progress)?;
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
    let to_declare = missing.iter().filter(|f| super::needs_declaring::needs_declaring(f, &unplaced, &holder_needs_line)).count();
    if to_declare > 0 {
        survey.done.push(format!("{} test files declare no level; cjin init --undeclared prints each with the line it needs \
            (path, a tab, the line), from what it was measured to use.", to_declare));
    }
    survey.notes.extend(notes);
    if let Some(text) = &pending {
        replace(&path, text)?;
    }
    Ok(report(&survey))
}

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
