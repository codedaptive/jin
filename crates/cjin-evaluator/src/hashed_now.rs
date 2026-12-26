use super::Evaluator;
use cjin_rows::{Row, LIST, STAT, UNREADABLE, WT};
use read_regular::PathKind;

impl Evaluator {
    pub(super) fn hashed_now(&self, row: &Row) -> String {
        if row.kind == LIST {
            if let Some((_, excluded)) = row.hash.split_once('/') {
                return self.filtered_listing(&row.name, excluded);
            }
        }
        match (row.kind.as_str(), &self.commit) {
            (WT, Some(tree)) => tree.state(&row.name),
            (STAT, Some(tree)) => match tree.state(&row.name).as_str() {
                "-" => "-".into(),
                "d" => "d".into(),
                _ => "f".into(),
            },
            (LIST, Some(tree)) => tree.list(&row.name),
            (LIST, None) if self.visible.is_some() && read_regular::look(&self.top.join(&row.name)) == PathKind::Special => {
                UNREADABLE.to_owned()
            }
            (LIST, None) if self.visible.is_some() => self.visible.as_ref().map_or_else(String::new, |v| v.list(&row.name)),
            _ => self.machine(row),
        }
    }
}
