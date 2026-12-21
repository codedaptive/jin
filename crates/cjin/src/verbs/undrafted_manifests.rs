use cjin_cases::{normal_path, path_within, RunnerConfig, ZoneConfig};
use std::collections::BTreeSet;

pub(crate) fn undrafted_manifests(left_out: &BTreeSet<String>, runners: &[RunnerConfig], zones: &[ZoneConfig]) -> BTreeSet<String> {
    left_out.iter().filter_map(|file| {
        let (folder, name) = file.rsplit_once('/')?;
        let kind = match name {
            "Cargo.toml" => "cargo",
            "Package.swift" => "swift",
            _ => return None,
        };
        let reached = |root: &str| if kind == "swift" { root == folder } else { path_within(root, folder) };
        let run = runners.iter().filter(|r| r.kind == kind).flat_map(|r| &r.roots).any(|root| reached(&normal_path(&root.path)));
        let drafted = zones.iter().flat_map(|z| &z.paths).any(|path| path_within(&normal_path(path), folder));
        (run && !drafted).then(|| folder.to_string())
    }).collect()
}
