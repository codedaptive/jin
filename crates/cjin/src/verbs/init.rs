//! `cjin init` (ruling 46).
use cjin_config::config_from_text;
use cjin_nodes::Tree;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use cjin_zonemap::{draft, report, zone_tables, Survey};
use std::collections::BTreeSet;

const EXAMPLE: &str = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/my-crate\"]";

/// Drafts the zone map when `jin.toml` declares no zone (one zone per build unit, from the runners' own package
/// lists: `cargo metadata` for a cargo runner; for a pytest runner, the repository's top-level Python packages,
/// wherever its tests are; for a swift runner, the targets `Package.swift` declares, a test target being no zone of
/// its own) and appends it to `jin.toml`, replacing the file in one step; zones that exist are never
/// changed. Then, every run, prints the map with every build unit, how far each zone reaches into another (Ting's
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
    if let Some(arg) = args.first() {
        return Err(format!("3:init takes no {arg}; run cjin init in the repository."));
    }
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
                for (name, folder, deps, test) in cjin_runner_swift::units(&repo.top, &roots, runner.program.as_deref()).map_err(|e| format!("4:{e}"))? {
                    survey.units.push((folder.clone(), Some(deps)));
                    if !test {
                        units.push((name, folder));
                    } else {
                        survey.names.insert(folder, name);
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
    if config.zones.is_empty() {
        let (zones, left) = draft(&units);
        if zones.is_empty() {
            survey.done.push("jin.toml declares no zone, and the runners' package lists hold no build unit; write the zones by hand.".into());
        } else {
            let written = format!("{}{}", text.trim_end_matches('\n').to_string() + "\n", zone_tables(&zones));
            config = config_from_text(&written, &path).map_err(|e| format!("3:the drafted zones are not valid ({e}); jin.toml is unchanged."))?;
            replace(&path, &written)?;
            survey.done.push(format!(
                "jin.toml declared no zone; cjin init wrote {} zones to it, one per build unit (a cargo package as cargo \
                 metadata lists it, a top-level Python package of the repository).", zones.len()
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
    for file in ting.test_files().map_err(|e| format!("3:{e}"))? {
        if let Some(level) = file.level.filter(|l| zone_levels.contains(&l)) {
            survey.zone_tests.insert(file.path, level);
        }
    }
    let mut kinds = BTreeSet::new();
    for zone in &survey.zones {
        let inside = |file: &String| zone.paths.iter().any(|p| file == p || file.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with('/')));
        let own: Vec<String> = survey.files.iter().filter(|f| inside(f)).cloned().collect();
        let among: Vec<String> = survey.zones.iter().filter(|z| z.name != zone.name).flat_map(|z| z.paths.clone()).collect();
        let reach = ting.dependents(&own, &among).map_err(|e| format!("3:{e}"))?;
        let stops = reach.stops();
        if !stops.is_empty() {
            return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync {}, then cjin init again.", stops.join("; "), repo.top.display()));
        }
        kinds.extend(reach.notes.iter().map(|note| note.kind.clone()));
        survey.used.insert(zone.name.clone(), reach.tests.into_keys().filter(|f| !inside(f)).collect());
    }
    if !kinds.is_empty() {
        survey.notes.push(format!("Ting marks its answers incomplete ({}), so a use it could not bind is missing and \
            one it bound by name only may be counted", kinds.into_iter().collect::<Vec<_>>().join(", ")));
    }
    Ok(report(&survey))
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
