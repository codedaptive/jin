use crate::{check_caller_env, check_levels, check_runners, check_zones, LEVELS_LINE};
use cjin_cases::{JinConfig, ToolFault};
use std::path::Path;

pub fn config_from_table(table: toml::Table, name: &Path) -> Result<JinConfig, String> {
    if matches!(
        table.get("check"),
        Some(toml::Value::Array(checks)) if !checks.is_empty() && checks.iter().all(toml::Value::is_table)
    ) {
        return Err(old_config(name));
    }
    validated(table, name).map_err(|cause| bad_config(&cause))
}

pub(super) fn bad_config(cause: &str) -> String {
    ToolFault::new("bad-config", "that line fixed, then the same command").error(cause)
}

fn validated(table: toml::Table, name: &Path) -> Result<JinConfig, String> {
    let file = name.display();
    let mut config: JinConfig = table.try_into().map_err(|e: toml::de::Error| {
        if e.message().starts_with("[limits] ") {
            return format!("{file}: {}", e.message());
        }
        format!("{file}: {}", e.to_string().trim_end())
    })?;
    for runner in &config.runners {
        if !["pytest", "cargo", "swift"].contains(&runner.kind.as_str()) {
            return Err(format!(
                "{file}: runner {} has kind {}; Jin 2.0 runs pytest, cargo and swift.",
                runner.name, runner.kind
            ));
        }
    }
    check_runners::check_runners(&config).map_err(|e| format!("{file}: {e}"))?;
    check_levels::check_levels(&config).map_err(|e| format!("{file}: {e}"))?;
    check_caller_env::check_caller_env(&config.caller_env, name)?;
    check_zones::check_written(&config).map_err(|e| format!("{file}: {e}"))?;
    for zone in &mut config.zones {
        zone.paths = zone.paths.iter().map(|p| cjin_cases::normal_path(p)).collect();
    }
    config.feedback.per_case = config.feedback.per_case.iter().map(|p| cjin_cases::normal_path(p)).collect();
    check_zones::check_zones(&config).map_err(|e| format!("{file}: {e}"))?;
    Ok(config)
}

fn old_config(name: &Path) -> String {
    let stem = name.file_stem().unwrap_or_default().to_string_lossy();
    let aside = name.with_file_name(format!("{stem}1.toml"));
    let (name, aside) = (name.display(), aside.display());
    let cause = format!(
        "{name} is in Jin 1's form ([[check]] tables); Jin 2.0 reads [[runner]] tables instead. To move it over:\n\
         1. Keep the old file aside, where Jin 2.0 never reads it: git mv {name} {aside}\n\
         2. Run cjin init: when it detects test runners at the repository top, it creates the new configuration with \
         a [[runner]] table for each.\n\
         3. Then carry your zones over, starting from the drafts cjin init writes, and finish them as it says.\n\
         4. Run cjin init --undeclared: it prints the declaration line each test file needs.\n\
         Only if cjin init detects no runner, in which case it creates no file: write the new configuration yourself, \
         with the level words, lowest first, and one [[runner]] per test runner, then run cjin init again before you \
         continue with your zones in step 3. Give each runner a unique name (one word without ':'), a kind (cargo, pytest or swift) \
         and roots (the folders it lists tests in, relative to the repository top). For example:\n{LEVELS_LINE}\n\n\
         [[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"catalog\", \"loans\"]"
    );
    ToolFault::new("old-config", format!("git mv {name} {aside}, then cjin init, then carry your zones over"))
        .error(&cause)
}
