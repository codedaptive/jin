use super::Evaluator;
use cjin_rows::{Row, DIRECTORY, LIST, STAT, UNREADABLE, WT};

impl Evaluator {
    pub(super) fn hashed_now(&self, row: &Row) -> String {
        if row.kind == LIST {
            if let Some((_, excluded)) = row.hash.split_once('/') {
                return self.filtered_listing(&row.name, excluded);
            }
        }
        match (row.kind.as_str(), &self.commit) {
            (WT, Some(tree)) if tree.state(&row.name) == DIRECTORY => {
                self.hashed_now(&Row::new(LIST, &row.name, ""))
            }
            (WT, Some(tree)) => tree.state(&row.name),
            (STAT, Some(tree)) => match tree.state(&row.name).as_str() {
                "-" => "-".into(),
                DIRECTORY => DIRECTORY.into(),
                _ => "f".into(),
            },
            (LIST, Some(tree)) => tree.list(&row.name, |rel, folder| self.passes_over(rel, folder)),
            (LIST, None) => match &self.visible {
                Some(_) if super::denied_now::denied_now(LIST, &self.top.join(&row.name)) => UNREADABLE.to_owned(),
                Some(tree) => tree.list(&row.name, |rel, folder| self.passes_over(rel, folder)),
                None => self.machine(row),
            },
            _ => self.machine(row),
        }
    }
}
