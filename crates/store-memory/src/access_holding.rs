use super::{execute::execute, CallState, Held, Memory, State};

impl Memory {
    pub(super) fn access_holding<T>(
        &self, call: &str,
        block: impl FnOnce(&mut State, Option<i64>, bool) -> Result<(T, Held, bool), String>,
    ) -> Result<T, String> {
        let mut tag = self.5.lock().map_err(|e| e.to_string())?;
        let (own, tracking) = match *tag {
            CallState::Open(_, id) => (Some(id), true),
            CallState::Tagged(_) => (None, true),
            CallState::Untagged | CallState::AgedOut(..) => (None, false),
        };
        execute(self, call, false, || self.2.held(), |state| {
            let (out, held, changed) = block(state, own, tracking)?;
            let wrote = held != Held::default() || changed;
            state.call_written(&mut tag, held, wrote, self.now());
            Ok(out)
        })
    }
}
