/// The word a receipt records, and a caller passes in `Here.tools`, for a declared tool whose version cannot be read
/// (spec s7 tools row, s8). A tool at this version never matches, so a receipt that records it, or that is asked
/// about on a machine that reports it, does not answer.
pub const UNREADABLE_VERSION: &str = "(unreadable)";
