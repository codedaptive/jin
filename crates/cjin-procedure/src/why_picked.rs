use crate::selection::Selection;

pub(crate) fn why_picked(
    picked: &Selection, changed: &[String], owned: bool, test: &str, file: &str, target: Option<(String, &dyn Fn(&str) -> bool)>,
) -> Vec<String> {
    let mut why: Vec<String> = picked.all.iter().filter(|_| owned)
        .chain(picked.files.get(file).into_iter().flatten())
        .chain(picked.ids.get(test).into_iter().flatten())
        .cloned().collect();
    if let Some((reason, holds)) = target {
        if picked.files.keys().chain(picked.uncertain.keys()).chain(changed).any(|file| holds(file)) {
            why.push(reason);
        }
    }
    why.dedup();
    why
}
