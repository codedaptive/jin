use crate::Ended;

impl Ended {
    pub fn build_output(self, what: &str) -> Result<String, String> {
        let prefix = match self.status.map(|status| status.code()) {
            Some(Some(0)) | None => "",
            Some(Some(_)) => "1:",
            Some(None) => "4:",
        };
        self.output(what).map_err(|error| format!("{prefix}{error}"))
    }
}
