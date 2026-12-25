use super::{execute::execute, CallState, Held, Memory, State};

fn stored_differs(before: State, after: &State) -> bool {
    State {
        call_id: after.call_id, calls: after.calls.clone(), call_holds: after.call_holds.clone(), ..before
    } != *after
}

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
            let before = matches!(*tag, CallState::Tagged(_) | CallState::Open(..)).then(|| state.clone());
            let (out, held) = block(state, own)?;
            let wrote = held != Held::default() || before.is_some_and(|before| stored_differs(before, state));
            state.call_written(&mut tag, held, wrote, self.now());
            Ok(out)
        })
    }
}
