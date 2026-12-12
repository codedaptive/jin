use std::path::Path;

use checks::{Check, Kind};

use super::shared_group::SharedGroup;
use super::union_words::union_words;
use crate::cargo::{split_cargo_test, CargoTestParts};
use crate::run::check_folder;

pub(crate) fn shared_groups(checks: &[Check], repo_root: &Path) -> Vec<SharedGroup> {
    let mut groups: Vec<(SharedGroup, Vec<CargoTestParts>)> = Vec::new();
    for check in checks {
        if check.kind != Kind::Test || check.runner.as_deref() != Some("cargo") || check.parallel {
            continue;
        }
        let Some(part) = split_cargo_test(&check.run) else { continue };
        let folder = check_folder(check, repo_root);
        let existing = groups.iter_mut().find(|(group, parts)| {
            group.folder == folder && group.env == check.env && compatible(&parts[0], &part)
        });
        if let Some((group, parts)) = existing {
            group.ids.push(check.id.clone());
            group.idle_secs = group.idle_secs.min(check.idle_secs);
            group.limit_secs = group.limit_secs.into_iter().chain(check.limit_secs).min();
            parts.push(part);
        } else {
            let group = SharedGroup {
                ids: vec![check.id.clone()],
                words: Vec::new(),
                folder,
                env: check.env.clone(),
                idle_secs: check.idle_secs,
                limit_secs: check.limit_secs,
            };
            groups.push((group, vec![part]));
        }
    }
    groups.into_iter().filter(|(_, parts)| parts.len() >= 2).map(|(group, parts)| {
        SharedGroup { words: union_words(&parts), ..group }
    }).collect()
}

fn compatible(first: &CargoTestParts, next: &CargoTestParts) -> bool {
    first.prefix == next.prefix && first.shared == next.shared && first.packages.is_empty() == next.packages.is_empty()
}
