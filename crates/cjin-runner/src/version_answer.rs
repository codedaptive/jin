use crate::Ended;

pub fn version_answer(ended: Result<Ended, String>) -> Option<String> {
    let ended = ended.ok()?;
    ended.status?.success().then(|| ended.stdout + &ended.stderr)
}
