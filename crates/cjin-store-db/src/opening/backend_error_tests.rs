use super::backend_error::backend_error;
use ccsrv_db::DbError;
use cjin_store::OpenError;
use std::path::Path;

#[test]
fn layout_zero_names_the_selected_store_for_upgrade() {
    let path = Path::new("state folder").join("proof.2.db");
    let error = DbError::Backend(
        "storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade".into(),
    );
    let refusal = backend_error(&path, error);
    assert_eq!(refusal, OpenError::UpgradeRequired(std::env::current_dir().unwrap().join(path)));
    assert_eq!(refusal.set_aside(), None);
}
