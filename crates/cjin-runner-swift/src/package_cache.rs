use crate::Swift;

impl Swift<'_> {
    pub(crate) fn package_cache(&self) -> String {
        self.ctx.state.join("swift/package-cache").to_string_lossy().into_owned()
    }
}
