use super::xml_event::XmlEvent;

/// The index in `events` of the `Close` that ends the element whose `Open` is at `open`; `events.len()` when it is
/// not there, which `xml_events` never gives since it refuses an unclosed tag.
pub(crate) fn close_index(events: &[XmlEvent], open: usize) -> usize {
    let mut depth = 0usize;
    for (index, event) in events.iter().enumerate().skip(open) {
        match event {
            XmlEvent::Open { .. } => depth += 1,
            XmlEvent::Close { .. } => {
                depth -= 1;
                if depth == 0 {
                    return index;
                }
            }
            XmlEvent::Text(_) => {}
        }
    }
    events.len()
}
