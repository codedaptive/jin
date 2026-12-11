//! not_receipt_fix: the next step for files under validation/jin/ that are not receipts (spec s7).

/// "remove <files>, or restore it from history" for one file, "... restore them ..." for more, the files joined ", "
/// in the order given, each one sh word (`shell_quote`, spec s5).
pub fn not_receipt_fix(files: &[String]) -> String {
    let it = if files.len() == 1 { "it" } else { "them" };
    let files: Vec<String> = files.iter().map(|f| crate::shell_quote(f)).collect();
    format!("remove {}, or restore {it} from history", files.join(", "))
}
