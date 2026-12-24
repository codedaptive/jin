use crate::World;
use cjin_rows::{never_equal, Row, OUT};

pub(crate) fn outside_moved(world: &World, path: &str, hash: &str) -> bool {
    never_equal(hash) || world.rows.current(&Row::new(OUT, path, hash)) != hash
}
