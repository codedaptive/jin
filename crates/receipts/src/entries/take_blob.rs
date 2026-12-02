use std::collections::BTreeMap;

/// The bytes held for blob `id` for one more path that uses it: copied while other uses are left, moved out of
/// `held` at its last use, so paths sharing a blob each get its bytes and the bytes are never copied once more than
/// needed. `uses` counts each id's uses still to come; an id with none left, or none held, gives `None`.
pub(crate) fn take_blob(
    held: &mut BTreeMap<String, Vec<u8>>,
    uses: &mut BTreeMap<&str, usize>,
    id: &str,
) -> Option<Vec<u8>> {
    let left = uses.get_mut(id).filter(|left| **left > 0)?;
    *left -= 1;
    if *left == 0 {
        held.remove(id)
    } else {
        held.get(id).cloned()
    }
}
