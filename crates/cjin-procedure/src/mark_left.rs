use crate::scope::within;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn mark_left(files: &mut BTreeMap<String, String>, left: &BTreeSet<String>,
    left_out: &BTreeSet<String>, left_out_folders: &BTreeSet<String>) {
    for file in left {
        if left_out_folders.contains(file) || file.ends_with('/') {
            let paths = [file.trim_end_matches('/').to_owned()];
            for (name, state) in files.iter_mut() {
                if left_out.contains(name) && within(&paths, name) {
                    *state = ABSENT.into();
                }
            }
        } else if let Some(state) = files.get_mut(file).filter(|_| left_out.contains(file)) {
            *state = ABSENT.into();
        }
    }
}
