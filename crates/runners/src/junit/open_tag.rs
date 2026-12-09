/// An open tag as `scan_open_tag` read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OpenTag {
    /// The element's name.
    pub(crate) name: String,
    /// The attributes in the order written, values decoded.
    pub(crate) attrs: Vec<(String, String)>,
    /// Whether the tag ended `/>`, so the element is closed already.
    pub(crate) self_closing: bool,
    /// The file's byte offset just past the tag's `>`.
    pub(crate) end: usize,
}
