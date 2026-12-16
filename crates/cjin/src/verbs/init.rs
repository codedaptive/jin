//! `cjin init` (ruling 46).
use cjin_config::config_from_text;
use cjin_nodes::Tree;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use cjin_zonemap::{add_paths, draft, placements, proposed_level, report, zone_tables, Survey};
use std::collections::{BTreeMap, BTreeSet};

const EXAMPLE: &str = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/my-crate\"]";

/// With `--undeclared`, prints only the test files that declare no level, one per line as `<path>\t<line>`, the line
/// in the file's comment form at the level it was measured for (ruling 55): the lowest when it uses only its own zone's
/// code, the first level above the zones when it uses other zones; nothing is written. Otherwise:
/// Drafts the zone map when `jin.toml` declares no zone (one zone per build unit, from the runners' own package
/// lists: `cargo metadata` for a cargo runner; for a pytest runner, the repository's top-level Python packages,
/// wherever its tests are; for a swift runner, the targets `Package.swift` declares, a test target being no zone of
/// its own) and appends it to `jin.toml`, replacing the file in one step; zones that exist are never
/// changed. The test files are those the runners list tests in (a runner whose listing fails: by their names, and
/// said). Each is measured by itself: Ting's direct uses of it, less those its build unit rules out. In zones drafted
/// now, a test file in no zone measured to use one zone's code has its path, or its whole test target's folder when
/// every file of it goes there, added to that zone; one using several is left outside and proposed at the level
/// above the zones (ruling 56). Zones that existed are only told what to add. Then, every run, prints the map with every build unit, how far each zone reaches into another (Ting's
/// direct dependents, one question per zone), and the steps that finish the map. Exit 3 with the cause and the fix
/// when `jin.toml` is missing or wrong or Ting cannot answer; 4 when Jin cannot run.
pub(crate) fn init(args: &[String]) -> i32 {
    match run(args) {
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

fn run(args: &[String]) -> Result<String, String> {
    let undeclared = match args {
        [] => false,
        [flag] if flag == "--undeclared" => true,
        [arg, ..] => return Err(format!("3:init takes only --undeclared, not {arg}; run cjin init in the repository.")),
    };
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = cjin_repo_git::open_repo(&cwd)?;
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| repo.top.join("jin.toml"), std::path::PathBuf::from);
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!("3:{}: {e}. Write it first with the level words, lowest first, and a [[runner]] per test runner, then run cjin init again:\n{EXAMPLE}", path.display())
    })?;
    let mut config = config_from_text(&text, &path).map_err(|e| format!("3:{e}"))?;
    let states = Git.file_states(&repo.top).map_err(|e| format!("4:{e}"))?;
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != "-").map(|(f, _)| f.clone()).collect();
    let mut survey = Survey { files, ..Survey::default() };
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
            config = config_from_text(&written, &path).map_err(|e| format!("3:the drafted zones are not valid ({e}); jin.toml is unchanged."))?;
            if !undeclared {
                replace(&path, &written)?;
            }
            survey.done.push(format!(
                "jin.toml declared no zone; cjin init wrote {} zones to it, one per build unit (a cargo package as cargo \
                 metadata lists it, a top-level Python package of the repository, a library target Package.swift declares).", zones.len()
            ));
        }
        survey.done.extend(left);
    } else {
        survey.done.push(format!("jin.toml declares {} zones; cjin init leaves them as they are.", config.zones.len()));
    }
    survey.zones = config.zones.clone();
    let tree = Tree::build(&config.levels, &config.zones, &survey.files);
    let top = tree.root().tier;
    let zone_levels: Vec<&String> = config.levels.iter().filter(|l| tree.tier_of(l).is_some_and(|t| t < top)).collect();
    survey.above = config.levels.iter().filter(|l| tree.tier_of(l) == Some(top)).cloned().collect();
    let ting = CliTing::from_env(&repo.top);
    let (mut tests, failed) = super::init_listed::listed_test_files(&ting)?;
    let kinds: BTreeSet<&str> = failed.iter().map(|(kind, _)| kind.as_str()).collect();
    tests.extend(test_like(&config, &survey.files, &test_units, &kinds));
    for (kind, why) in &failed {
        survey.done.push(format!("the {kind} runner's listing failed, so its test files are told by their names until it lists: {why}"));
    }
    let mut declared = BTreeMap::new();
    for file in ting.test_files().map_err(|e| format!("3:{e}"))? {
        if let Some(level) = file.level {
            if zone_levels.contains(&&level) {
                survey.zone_tests.insert(file.path.clone(), level.clone());
            }
            declared.insert(file.path, level);
        }
    }
    let missing: BTreeSet<String> = tests.iter().filter(|f| !declared.contains_key(*f)).cloned().collect();
    tests.extend(declared.keys().cloned());
    let notes = measure(&ting, &repo.top, &mut survey, &tests)?;
    let unit_folders: Vec<String> = test_units.iter().map(|(folder, _)| folder.clone()).collect();
    let (placed, outside) = placements(&survey, &tests, &unit_folders);
    let lowest = config.levels.first().cloned().unwrap_or_default();
    let above = survey.above.first().cloned().unwrap_or_else(|| lowest.clone());
    if undeclared {
        let placed_files: BTreeSet<&String> = missing.iter().filter(|f| placed.iter().any(|(_, p)| cjin_cases::path_within(p, f))).collect();
        let lines: Vec<String> = missing.iter().map(|file| {
            let level = proposed_level(&survey, file, drafted && placed_files.contains(file), &lowest, &above);
            let marker = cjin_procedure::comment_marker(file).unwrap_or("//");
            format!("{file}\t{marker} codechi:test {level}\n")
        }).collect();
        return Ok(lines.concat());
    }
    if !placed.is_empty() && !drafted {
        for (zone, file) in &placed {
            survey.done.push(format!("{file} sits beside the code and was measured to use only zone {zone}'s code; add {file:?} \
                to zone {zone}'s paths in jin.toml to prove it with the zone (cjin init never changes zones that exist)."));
        }
    } else if !placed.is_empty() {
        let now = std::fs::read_to_string(&path).map_err(|e| format!("4:{}: {e}", path.display()))?;
        let edited = add_paths(&now, &placed).and_then(|text| config_from_text(&text, &path).ok().map(|config| (text, config)));
        match edited {
            Some((text, edited)) => {
                replace(&path, &text)?;
                config = edited;
                for (zone, file) in &placed {
                    survey.done.push(format!("{file} sits beside the code and was measured to use only zone {zone}'s code; cjin \
                        init added its path to zone {zone} (ruling 56)."));
                }
                survey.zones = config.zones.clone();
                survey.notes.clear();
                measure(&ting, &repo.top, &mut survey, &tests)?;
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
    Ok(report(&survey))
}

/// Asks Ting, for each zone, which files outside it use its files directly (`survey.used`), among the other zones'
/// paths and the test files in no zone; returns the note on incomplete answers, if any.
fn measure(ting: &CliTing, top: &std::path::Path, survey: &mut Survey, tests: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let zone_of = |file: &String| survey.zones.iter().any(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, file)));
    let loose: Vec<String> = tests.iter().filter(|f| !zone_of(f)).cloned().collect();
    let mut kinds = BTreeSet::new();
    let mut used = BTreeMap::new();
    for zone in &survey.zones {
        let inside = |file: &String| zone.paths.iter().any(|p| cjin_cases::path_within(p, file));
        let own: Vec<String> = survey.files.iter().filter(|f| inside(f)).cloned().collect();
        let mut among: Vec<String> = survey.zones.iter().filter(|z| z.name != zone.name).flat_map(|z| z.paths.clone()).collect();
        among.extend(loose.iter().cloned());
        let reach = ting.dependents(&own, &among).map_err(|e| format!("3:{e}"))?;
        let stops = reach.stops();
        if !stops.is_empty() {
            return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync {}, then cjin init again.", stops.join("; "), top.display()));
        }
        kinds.extend(reach.notes.iter().map(|note| note.kind.clone()));
        used.insert(zone.name.clone(), reach.tests.into_keys().filter(|f| !inside(f)).collect());
    }
    survey.used = used;
    Ok((!kinds.is_empty()).then(|| format!("Ting marks its answers incomplete ({}), so a use it could not bind is missing and \
        one it bound by name only may be counted", kinds.into_iter().collect::<Vec<_>>().join(", "))).into_iter().collect())
}

/// The repository's files that are test files by where and how they are named, for the runners of `kinds` (those
/// whose listing failed) that `config` has: a Rust file directly in a `tests/` folder (or a `tests/<name>/main.rs`),
/// or a `tests.rs` or `*_tests.rs`; a Python `test_*.py` or `*_test.py`; a Swift file in a test target's folder
/// (`test_units`).
fn test_like(config: &cjin_cases::JinConfig, files: &[String], test_units: &[(String, Vec<String>)], kinds: &BTreeSet<&str>) -> BTreeSet<String> {
    let has = |kind: &str| kinds.contains(kind) && config.runners.iter().any(|r| r.kind == kind);
    files.iter().filter(|file| {
        let parts: Vec<&str> = file.split('/').collect();
        let name = parts.last().copied().unwrap_or_default();
        let rust = has("cargo") && name.ends_with(".rs") && (
            parts.len() >= 2 && parts[parts.len() - 2] == "tests"
                || parts.len() >= 3 && parts[parts.len() - 3] == "tests" && name == "main.rs"
                || name == "tests.rs" || name.ends_with("_tests.rs"));
        let python = has("pytest") && name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py"));
        let swift = has("swift") && name.ends_with(".swift") && test_units.iter().any(|(folder, _)| cjin_cases::path_within(folder, file));
        rust || python || swift
    }).cloned().collect()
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
