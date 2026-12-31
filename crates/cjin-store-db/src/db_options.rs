use ccsrv_db::{persistence_kit::InstallKeyBackup, DbOptions, ProductName};
use cjin_store::OpenError;

pub fn db_options() -> Result<DbOptions, OpenError> {
    let product = ProductName::new("ccjin")
        .map_err(|_| OpenError::Unreadable("database setup: the product name was refused".to_string()))?;
    let backup = InstallKeyBackup::platform_default().map_err(|_| {
        OpenError::Unreadable(
            "database setup: no install key backup location; set HOME to an absolute path".to_string(),
        )
    })?;
    Ok(DbOptions::new(product).with_install_key_backup(backup))
}

#[cfg(test)]
#[path = "db_options_tests.rs"]
mod tests;
