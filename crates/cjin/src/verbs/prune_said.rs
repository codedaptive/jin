use cjin_store::Pruned;

pub(super) fn prune_said(pruned: &Pruned, json: bool) -> String {
    let Pruned { results, receipts, outputs, bytes_before, bytes_after, vacuumed, vacuum_error } = pruned;
    if json {
        let error = serde_json::to_string(vacuum_error).unwrap_or_else(|_| "null".into());
        return format!(
            "{{\"version\":1,\"results\":{results},\"receipts\":{receipts},\"outputs\":{outputs},\
             \"bytes_before\":{bytes_before},\"bytes_after\":{bytes_after},\"vacuumed\":{vacuumed},\"vacuum_error\":{error}}}\n"
        );
    }
    let mut text = format!(
        "prune removed {results} results, {receipts} receipts and {outputs} outputs.\n\
         the store was {bytes_before} bytes and is now {bytes_after} bytes.\n"
    );
    match vacuum_error {
        None => text.push_str("it compacted the store's file.\n"),
        Some(reason) => text.push_str(&format!(
            "it did not compact the store's file ({reason}): the space removed stays inside the file for reuse, \
             so the store does not grow while it lasts.\n"
        )),
    }
    text
}
