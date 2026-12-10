//! cover_takes_in: what a check's cover takes in beside its paths, as `ccjin show` prints it in text and JSON.
use receipts::Receipt;

/// The receipt's `also`, `starts` and `pins`, in that order (spec s8). `also` is the definition's `also` member's
/// strings in order, skipping any item that is not a string, and empty when it is not an array. `starts` is the
/// definition's `starts` member when it is a string, else empty. `pins` is the pinning files of the definition's
/// runner (`runners::pinning_files_for`) that the receipt's `code.files` holds, in the runner's order: a receipt with
/// no `code.files` shows none.
pub(crate) fn cover_takes_in(receipt: &Receipt) -> [(&'static str, Vec<String>); 3] {
    let definition = &receipt.check.definition;
    let also = definition["also"]
        .as_array()
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    let starts = definition["starts"].as_str().map(str::to_owned).into_iter().collect();
    let pins = runners::pinning_files_for(definition["runner"].as_str())
        .iter()
        .filter(|pin| receipt.code.files.contains_key(**pin))
        .map(|pin| (*pin).to_owned())
        .collect();
    [("also", also), ("starts", starts), ("pins", pins)]
}
