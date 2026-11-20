/// One piece of a well-formed XML document, in document order, as `xml_events` gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum XmlEvent {
    /// An element starts: its name and its attributes in the order written, values decoded.
    Open { name: String, attrs: Vec<(String, String)> },
    /// The element of this name ends. A self-closing tag gives an `Open` and then this.
    Close { name: String },
    /// Text inside an element, entities decoded, or a CDATA section's text unchanged. Plain text that is only
    /// white space is left out; a CDATA section is always kept.
    Text(String),
}
