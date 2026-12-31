use super::{execute::execute, Held, Memory, State};

fn stored_differs(before: State, after: &State) -> bool {
    State {
        first_commit: after.first_commit.clone(), call_id: after.call_id,
        calls: after.calls.clone(), call_holds: after.call_holds.clone(), ..before
    } != *after
}

impl Memory {
    pub(super) fn access<T>(
        &self, call: &str, read: bool, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        if read {
            return execute(self, call, true, || self.2.held(), block);
        }
        self.access_holding(call, |state, _, tracking| {
            let before = tracking.then(|| state.clone());
            let out = block(state)?;
            Ok((out, Held::default(), before.is_some_and(|before| stored_differs(before, state))))
        })
    }
}
