use std::num::NonZeroU32;

use crate::process_row::ProcessRow;
use crate::run;
use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;
use crate::tree_of::tree_of;

pub(crate) fn term_tree(root: u32, rows: Option<&[ProcessRow]>) {
    let mut tree = rows.map_or_else(Vec::new, |rows| tree_of(rows, root));
    tree.push(root);
    for pid in tree.into_iter().filter_map(NonZeroU32::new) {
        let _ = run(&signal_cmd(pid, Signal::Term));
    }
}
