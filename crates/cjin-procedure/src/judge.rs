use crate::claimed::{file_checked, recorded, row_now};
use crate::missing_env::missing_env;
use crate::older::Older;
use cjin_repo::FileStates;
use cjin_rows::{never_equal, Row, RowSource, CLAIM, LIST, NODE, STAT, WT};
use std::collections::{HashMap, HashSet};

pub(crate) struct Judge<'a> {
    pub caller_env: &'a [String],
    pub states: &'a FileStates,
    pub rows: &'a dyn RowSource,
    pub zone: &'a dyn Fn(&str) -> String,
    pub inside: &'a dyn Fn(&str) -> bool,
}

impl Judge<'_> {
    pub(crate) fn holds(
        &self,
        stored: &[Row],
        groups: &HashMap<(String, String), Vec<Row>>,
        claims: &[Row],
        exempt: &dyn Fn(&Row, &[Row]) -> bool,
        older: &Older,
    ) -> Result<bool, String> {
        let built: HashSet<Row> = cjin_diff::built(stored, groups).into_iter().collect();
        let observed = cjin_diff::observed(stored, groups);
        let rows = cjin_diff::expand_groups(stored, groups);
        Ok(missing_env(self.caller_env, &rows).is_none()
            && claims.iter().all(|claim| recorded(&rows, claim))
            && !rows.iter().any(|r| self.counts(r, &built) && self.changed(r) && !exempt(r, &observed))
            && older.holds(&rows)?)
    }

    fn counts(&self, row: &Row, built: &HashSet<Row>) -> bool {
        !matches!(row.kind.as_str(), WT | STAT | LIST) || built.contains(row) || (self.inside)(&row.name)
    }

    fn changed(&self, row: &Row) -> bool {
        if never_equal(&row.hash) {
            return true;
        }
        match row.kind.as_str() {
            CLAIM => file_checked(self.states, self.rows, &row.name) != row.hash,
            WT | STAT => row_now(self.states, self.rows, row) != row.hash,
            NODE => (self.zone)(&row.name) != row.hash,
            _ => self.rows.current(row) != row.hash,
        }
    }
}

#[cfg(test)]
#[path = "judge_tests.rs"]
mod tests;
