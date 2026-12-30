use super::{child_rel::child_rel, missing::missing, reached::Reached};
use cjin_rows::{ABSENT, UNREADABLE};
use read_regular::PathShape;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

struct Member {
    name: String,
    folder: Option<bool>,
    link: bool,
    target: Option<String>,
}

pub(super) fn outside_names(dir: &Path, private: &dyn Fn(&str) -> bool) -> super::outside_walk::OutsideWalk {
    if matches!(read_regular::shape(dir), PathShape::Absent) {
        return (ABSENT.into(), Vec::new(), Vec::new());
    }
    let mut roots = Vec::new();
    let mut unreadable = false;
    let mut cache = HashMap::new();
    let mut records = root_records(dir, &mut unreadable);
    let mut files = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), String::new(), Vec::new(), 0, true)];
    while let Some((path, prefix, mut chain, links, root)) = stack.pop() {
        let (folder, unresolved) = plain_path::canonical_or_named(&path, missing);
        if chain.contains(&folder) {
            continue;
        }
        chain.push(folder.clone());
        let Some(members) = cache.entry(folder.clone()).or_insert_with(|| listing(&folder, &mut unreadable)) else {
            continue;
        };
        if root && !unresolved {
            roots.push((PathBuf::from(&prefix), folder.clone()));
        }
        for member in members.iter() {
            let rel = child_rel(&prefix, &member.name);
            if private(&rel) {
                continue;
            }
            let path = folder.join(&member.name);
            let links = links + usize::from(member.link);
            if member.folder == Some(true) {
                stack.push((path, rel.clone(), chain.clone(), links, member.link));
            } else {
                let key = if member.link { plain_path::key_or_named(&path, missing).0 } else { path };
                files.push(Reached { name: dir.join(&rel), links, key });
            }
            records.push((rel, member.target.clone()));
        }
    }
    let hash = cjin_tree::names_hash(records.iter().map(|(name, target)| (name.as_str(), target.as_deref())));
    (if unreadable { format!("{UNREADABLE}{hash}") } else { hash }, files, roots)
}

fn root_records(dir: &Path, unreadable: &mut bool) -> Vec<(String, Option<String>)> {
    if !dir.symlink_metadata().is_ok_and(|metadata| metadata.is_symlink()) {
        return Vec::new();
    }
    match (text(dir.to_path_buf()), dir.read_link().ok().and_then(text)) {
        (Some(name), Some(target)) => vec![(name, Some(target))],
        _ => {
            *unreadable = true;
            Vec::new()
        }
    }
}

fn listing(dir: &Path, unreadable: &mut bool) -> Option<Vec<Member>> {
    let Ok(entries) = fs::read_dir(dir) else {
        *unreadable = true;
        return None;
    };
    let mut members = Vec::new();
    for entry in entries {
        let Some(name) = entry.ok().and_then(|e| text(e.file_name().into())) else {
            *unreadable = true;
            continue;
        };
        let path = dir.join(&name);
        let Ok(metadata) = path.symlink_metadata() else {
            *unreadable = true;
            members.push(Member { name, folder: None, link: false, target: None });
            continue;
        };
        if metadata.is_symlink() {
            let target = path.read_link().ok().and_then(text);
            *unreadable |= target.is_none();
            members.push(Member { name, folder: Some(path.is_dir()), link: true, target });
        } else {
            members.push(Member { name, folder: Some(metadata.is_dir()), link: false, target: None });
        }
    }
    Some(members)
}

fn text(path: PathBuf) -> Option<String> {
    path.into_os_string().into_string().ok().filter(|s| !s.contains(char::REPLACEMENT_CHARACTER))
}
