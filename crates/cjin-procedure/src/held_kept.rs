use crate::declaration_edits::declaration_edits;
use crate::declaration_only::declaration_only;
use crate::node_files::node_files;
use crate::own_kept::own_kept;
use crate::owner_of::owner_of;
use crate::zone_edits::zone_edits;
use cjin_cases::JinConfig;
use cjin_nodes::{Tree, ROOT};
use cjin_repo::FileStates;
use cjin_rows::{never_equal, Row, CLAIM, NODE, WT};
use std::collections::BTreeSet;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn held_kept(
    config: &JinConfig, top: &Path, repo: &dyn cjin_repo::Repository, states: &FileStates, runners: &dyn crate::Runners,
    store: &dyn cjin_store::Store, test_files: &BTreeSet<String>, (tree, places): (&Tree, &[(String, String)]), test: &str, rows: &[Row],
) -> Result<BTreeSet<Row>, cjin_runner::RunFault> {
    let zone = |id: &str| tree.children(ROOT).into_iter().find(|n| n.id == id);
    let zone_now = |id: &str| zone(id).map(|node| states.code_hash(&node.paths));
    let moved = |row: &Row| !never_equal(&row.hash) && match row.kind.as_str() {
        WT | CLAIM => states.file(&row.name) != row.hash,
        NODE => zone_now(&row.name).is_some_and(|now| now != row.hash),
        _ => false,
    };
    if !rows.iter().any(moved) {
        return Ok(BTreeSet::new());
    }
    let own = owner_of(config, runners, test, true)?.unwrap_or_default();
    let own_now = states.file(&own);
    declaration_only(
        rows, (&own, own_now),
        &mut |then| own_kept(repo, top, config, tree, test_files, (&own, then, own_now), places),
        &zone_now,
        &mut |id, code| {
            let Some(node) = zone(id) else { return Ok(Vec::new()) };
            zone_edits(store, &config.levels, id, code, &node_files(node, states))
        },
        &mut |e| declaration_edits(repo, top, test_files, &e),
    )
}
