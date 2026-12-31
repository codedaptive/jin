use super::db_options;
use ccsrv_db::{persistence_kit::InstallKeyBackup, DbOptions, ProductName};

#[test]
fn every_open_uses_ccjin_and_the_platform_key_backup() {
    let product = ProductName::new("ccjin").unwrap();
    let backup = InstallKeyBackup::platform_default().unwrap();
    assert_eq!(db_options(), Ok(DbOptions::new(product).with_install_key_backup(backup)));
}
