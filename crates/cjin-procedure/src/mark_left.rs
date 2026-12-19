use crate::scope::within;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn mark_left(files: &mut BTreeMap<String, String>, left: &BTreeSet<String>) {
    for file in left {
        if let Some(folder) = file.strip_suffix('/') {
            let paths = [folder.to_owned()];
            for (name, state) in files.iter_mut() {
                if within(&paths, name) {
                    *state = ABSENT.into();
                }
            }
        } else if let Some(state) = files.get_mut(file) {
            *state = ABSENT.into();
        }
    }
}
