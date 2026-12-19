//! Whether a receipt still holds (rulings 23 and 34).
use crate::World;
use cjin_rows::{Row, OUT};
use cjin_store::Receipt;

/// Why `receipt` no longer holds, or None when it does: each declared outside file it carries still has the bytes it
/// stored, and every receipt below it that it relied on is still stored and holds in turn.
pub(crate) fn broken(world: &World, receipt: &Receipt) -> Result<Option<String>, String> {
    if let Some((path, _)) = receipt.outside.iter().find(|(p, h)| world.rows.current(&Row::new(OUT, p.as_str(), h.as_str())) != **h) {
        return Ok(Some(format!("{path} changed")));
    }
    for child in &receipt.children {
        let below = world.store.receipt(child).map_err(|e| format!("4:{e}"))?;
        let Some(below) = below else {
            return Ok(Some(format!("the receipt below it, {}, no longer holds", &child[..child.len().min(12)])));
        };
        if let Some(why) = broken(world, &below)? {
            return Ok(Some(format!("{} {}: {why}", below.node, below.level)));
        }
    }
    Ok(None)
}
