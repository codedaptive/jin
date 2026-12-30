use crate::draft_inventory::DraftInventory;
use crate::draft_outcome::DraftOutcome;
use crate::MissingStore;
use cjin_rows::registration_key;
use cjin_runner::Discovery;
use cjin_store::Inventories;

pub(crate) fn keep_listing(
    db: &MissingStore<'_>, source: &str, found: &Discovery, test_files: &[(String, String)],
) -> Result<String, String> {
    let key = registration_key(&found.rows);
    let drafted = db.draft_listing_inventory(source, || DraftInventory {
        key: key.clone(),
        rows: found.rows.clone(),
        outcome: DraftOutcome::Listed {
            tests: found.tests.clone(), ignored: found.ignored.clone(), test_files: test_files.to_vec(),
        },
    });
    if !drafted {
        db.save_inventory_needing(source, &key, &found.rows, &found.tests, &found.ignored, None, test_files)?;
    }
    Ok(key)
}
