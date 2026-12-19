use super::{Memory, State, Unusable};
use std::time::Instant;

impl Memory {
    pub(super) fn access<T>(
        &self, call: &str, read: bool, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        if let Some(first) = self.2.get() {
            return Err(first.to_string());
        }
        let since = Instant::now();
        if read {
            self.deadline().check(call, since).map_err(|e| self.2.get_or_init(|| e).to_string())?;
        }
        let result = self.0.lock().map_err(|e| e.to_string()).and_then(|mut state| block(&mut state));
        if read {
            self.deadline().spend(since);
        }
        let result = result.map_err(|error| {
            if call == "save_receipt" && error.starts_with(cjin_store::REFUSED_RECEIPT) {
                return error;
            }
            self.2.get_or_init(|| Unusable::new(format!(
                "{call}: {error}; the tests it would have answered run fresh"
            ))).to_string()
        });
        if let (false, Err(overrun)) = (read, self.deadline().check_save(call, since)) {
            self.2.get_or_init(|| overrun);
        }
        result
    }
}
