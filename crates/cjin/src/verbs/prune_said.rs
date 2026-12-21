use cjin_store::Pruned;

pub(super) fn prune_said(pruned: Option<&Pruned>, json: bool) -> String {
    let Some(Pruned { results, receipts, outputs, bytes_before, bytes_after, vacuumed }) = pruned else {
        let reason = "git did not answer for the live branches and folders";
        return if json {
            format!("{{\"version\":1,\"pruned\":false,\"reason\":\"{reason}\"}}\n")
        } else {
            format!("prune removed nothing: {reason}, so no result could be judged (rule 12.5). The same command tries again.\n")
        };
    };
    if json {
        return format!(
            "{{\"version\":1,\"pruned\":true,\"results\":{results},\"receipts\":{receipts},\"outputs\":{outputs},\
            \"bytes_before\":{bytes_before},\"bytes_after\":{bytes_after},\"vacuumed\":{vacuumed}}}\n"
        );
    }
    let compacted = if *vacuumed {
        "it compacted the store's file and held the store meanwhile: other calls found it not ready and stopped (rule 7.8)."
    } else {
        "it could not compact the store's file; the next cjin prune tries again."
    };
    format!(
        "prune removed {results} results, {receipts} receipts and {outputs} outputs.\n\
         the store was {bytes_before} bytes and is now {bytes_after} bytes.\n{compacted}\n"
    )
}
