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
            late: Default::default(),
            mark_error: Default::default(),
            change_time: crate::change_time::change_time,
            marks: Default::default(),
            mark_deadline: cjin_rows::MARK_DEADLINE,
            #[cfg(not(windows))]
            mark_folder: Default::default(),
        })
    }
}
