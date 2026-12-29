use std::path::Path;

impl super::Changes {
    pub fn new(top: &Path) -> Result<Self, String> {
        let root = plain_path::canonical(top, |_| false).map_err(|e| format!("{}: {e}", top.display()))?;
        Ok(Self {
            root,
            tracked: None,
            changed: Default::default(),
            named: Default::default(),
            lost: Default::default(),
            change_time: crate::change_time::change_time,
        })
    }
}
