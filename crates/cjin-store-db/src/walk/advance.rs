use super::Walk;
use super::sweep_blocks::sweep_blocks;
use super::sweep_build_writes::sweep_build_writes;
use super::sweep_builds::sweep_builds;
use super::sweep_groups::sweep_groups;
use super::sweep_history::sweep_history;
use super::sweep_orphans::sweep_orphans;
use super::sweep_programs::sweep_programs;
use super::sweep_row_hashes::sweep_row_hashes;
use super::sweep_rows::sweep_rows;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

impl Walk {
    pub(crate) fn advance(&mut self, store: &dyn RowStore, cursor: &[String]) -> Result<Option<Vec<String>>, DbError> {
        let (phase, after) = cursor.split_first().map_or(("", &[][..]), |(p, tail)| (p.as_str(), tail));
        match phase {
            "tests" | "tests-again" => self.advance_test(store, after.first(), phase == "tests-again"),
            "listings" => self.advance_listing(store, after.first().map(String::as_str)),
            "history" => sweep_history(store, after, self.started, &mut self.unread),
            _ => self.advance_sweep(store, cursor, phase, after),
        }
    }

    fn advance_sweep(
        &mut self, store: &dyn RowStore, cursor: &[String], phase: &str, after: &[String],
    ) -> Result<Option<Vec<String>>, DbError> {
        let (tail, next) = match phase {
            "orphans" => (sweep_orphans(store, after, &mut self.unread)?, "file_times"),
            "file_times" => (super::sweep_file_times::sweep_file_times(store, after, &mut self.unread)?, "blocks"),
            "blocks" => (sweep_blocks(store, after, &mut self.unread)?, "rows"),
            "rows" => (sweep_rows(store, after, &mut self.unread)?, "groups"),
            "groups" => (sweep_groups(store, after, &mut self.unread)?, "row_hashes"),
            "row_hashes" => (sweep_row_hashes(store, after, &mut self.unread)?, "programs"),
            "programs" => (sweep_programs(store, after, &mut self.unread)?, "builds"),
            "builds" => (sweep_builds(store, &self.build_cutoff, &mut self.unread)?, "build_writes"),
            "build_writes" => (sweep_build_writes(store, after, &mut self.unread)?, "history"),
            _ => return self.advance_receipts(store, cursor),
        };
        Ok(Some(match tail {
            Some(mut more) => { more.insert(0, phase.into()); more }
            None => vec![next.into()],
        }))
    }
}
