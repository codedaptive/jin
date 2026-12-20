use crate::Swift;

impl Swift<'_> {
    pub(crate) fn cache_path(&self) -> Result<String, String> {
        let path = self.ctx.state.join("swift").join("packages");
        std::fs::create_dir_all(&path).map_err(|e| format!("4:{}: {e}", path.display()))?;
        Ok(path.to_string_lossy().into_owned())
    }
}
