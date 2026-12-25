use super::{execute::execute, CallState, Held, Memory, State};

impl Memory {
    pub(super) fn access_holding<T>(
        &self, call: &str, block: impl FnOnce(&mut State, Option<i64>) -> Result<(T, Held), String>,
    ) -> Result<T, String> {
        let mut tag = self.5.lock().map_err(|e| e.to_string())?;
        let own = match *tag {
            CallState::Open(_, id) => Some(id),
            _ => None,
        };
        execute(self, call, false, || self.2.held(), |state| {
            let (out, held) = block(state, own)?;
            state.call_written(&mut tag, held, self.now());
            Ok(out)
        })
    }
}
