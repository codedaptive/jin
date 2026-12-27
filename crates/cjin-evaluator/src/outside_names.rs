use super::child_rel::child_rel;
use cjin_rows::{ABSENT, UNREADABLE};
use read_regular::PathShape;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

struct Member {
    name: String,
    folder: Option<bool>,
    target: Option<String>,
}

pub(super) fn outside_names(dir: &Path, passes_over: &dyn Fn(&str, bool) -> bool) -> String {
    if matches!(read_regular::shape(dir), PathShape::Absent) {
        return ABSENT.into();
    }
    let mut unreadable = false;
    let mut cache = HashMap::new();
    let mut records = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), String::new(), Vec::new())];
    while let Some((path, prefix, mut chain)) = stack.pop() {
        let folder = path.canonicalize().unwrap_or(path);
        if chain.contains(&folder) {
            continue;
        }
        chain.push(folder.clone());
        let members = cache.entry(folder.clone()).or_insert_with(|| listing(&folder, &mut unreadable));
        for member in members.iter() {
            let rel = child_rel(&prefix, &member.name);
            if member.folder.is_some_and(|is_dir| passes_over(&rel, is_dir)) {
                continue;
            }
            if member.folder == Some(true) {
                stack.push((folder.join(&member.name), rel.clone(), chain.clone()));
            }
            records.push((rel, member.target.clone()));
        }
    }
    let hash = cjin_tree::names_hash(records.iter().map(|(name, target)| (name.as_str(), target.as_deref())));
    if unreadable { format!("{UNREADABLE}{hash}") } else { hash }
}

fn listing(dir: &Path, unreadable: &mut bool) -> Vec<Member> {
    let Ok(entries) = fs::read_dir(dir) else {
        *unreadable = true;
        return Vec::new();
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
            members.push(Member { name, folder: None, target: None });
            continue;
        };
        if metadata.is_symlink() {
            let target = path.read_link().ok().and_then(text);
            *unreadable |= target.is_none();
            members.push(Member { name, folder: Some(path.is_dir()), target });
        } else {
            members.push(Member { name, folder: Some(metadata.is_dir()), target: None });
        }
    }
    members
}

fn text(path: PathBuf) -> Option<String> {
    path.into_os_string().into_string().ok().filter(|s| !s.contains(char::REPLACEMENT_CHARACTER))
}
