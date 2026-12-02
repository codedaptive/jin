use super::decode_entities::decode_entities;
use super::is_xml_name::is_xml_name;
use super::scan_open_tag::scan_open_tag;
use super::xml_event::XmlEvent;

/// What `xml_events` has read so far.
#[derive(Default)]
struct Reading {
    events: Vec<XmlEvent>,
    open: Vec<String>,
    root_closed: bool,
}

/// The events of `text`, read as one XML document with exactly one root element. The prolog, other processing
/// instructions, comments and `<!DOCTYPE ...>` are skipped. Anything not well-formed is an error giving a short
/// reason, with the byte offset where it was found when it has one.
pub(crate) fn xml_events(text: &str) -> Result<Vec<XmlEvent>, String> {
    let mut reading = Reading::default();
    let mut pos = 0;
    while pos < text.len() {
        pos = if text[pos..].starts_with('<') {
            markup(text, pos, &mut reading)?
        } else {
            text_run(text, pos, &mut reading)?
        };
    }
    if let Some(name) = reading.open.last() {
        return Err(format!("unclosed tag <{name}> at the end of the file (byte {})", text.len()));
    }
    if !reading.root_closed {
        return Err("no root element".to_string());
    }
    Ok(reading.events)
}

/// Reads the text from `pos` up to the next `<`; gives the offset of that `<` or the end.
fn text_run(text: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    let end = text[pos..].find('<').map_or(text.len(), |i| pos + i);
    let raw = &text[pos..end];
    if raw.trim().is_empty() {
        return Ok(end);
    }
    if reading.open.is_empty() {
        return Err(format!("text outside the root element at byte {pos}"));
    }
    let decoded = decode_entities(raw).map_err(|reason| format!("{reason} at byte {pos}"))?;
    reading.events.push(XmlEvent::Text(decoded));
    Ok(end)
}

/// Reads the markup whose `<` is at `pos`; gives the offset just past it.
fn markup(text: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    let rest = &text[pos..];
    if rest.starts_with("<?") {
        return skip_past(text, pos, "<?", "?>", "processing instruction");
    }
    if rest.starts_with("<!--") {
        return skip_past(text, pos, "<!--", "-->", "comment");
    }
    if rest.starts_with("<![CDATA[") {
        return cdata(text, pos, reading);
    }
    if rest.starts_with("<!") {
        return skip_past(text, pos, "<!", ">", "declaration");
    }
    if rest.starts_with("</") {
        return close(text, pos, reading);
    }
    open(text, pos, reading)
}

/// The offset just past the first `closer` after the `opener` at `pos`.
fn skip_past(text: &str, pos: usize, opener: &str, closer: &str, what: &str) -> Result<usize, String> {
    let from = pos + opener.len();
    text[from..]
        .find(closer)
        .map(|i| from + i + closer.len())
        .ok_or_else(|| format!("unterminated {what} at byte {pos}"))
}

fn cdata(text: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    let start = pos + "<![CDATA[".len();
    let len = text[start..].find("]]>").ok_or_else(|| format!("unterminated CDATA section at byte {pos}"))?;
    if reading.open.is_empty() {
        return Err(format!("CDATA outside the root element at byte {pos}"));
    }
    reading.events.push(XmlEvent::Text(text[start..start + len].to_string()));
    Ok(start + len + "]]>".len())
}

fn close(text: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    let end = skip_past(text, pos, "</", ">", "close tag")?;
    let name = text[pos + 2..end - 1].trim_end();
    if !is_xml_name(name) {
        return Err(format!("bad close tag name {name:?} at byte {pos}"));
    }
    match reading.open.pop() {
        None => Err(format!("close </{name}> with nothing open at byte {pos}")),
        Some(open) if open != name => Err(format!("mismatched close </{name}> for <{open}> at byte {pos}")),
        Some(_) => {
            reading.root_closed = reading.open.is_empty();
            reading.events.push(XmlEvent::Close { name: name.to_string() });
            Ok(end)
        }
    }
}

fn open(text: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    if reading.root_closed {
        return Err(format!("a second element after the root element at byte {pos}"));
    }
    let tag = scan_open_tag(text, pos)?;
    reading.events.push(XmlEvent::Open { name: tag.name.clone(), attrs: tag.attrs });
    if tag.self_closing {
        reading.events.push(XmlEvent::Close { name: tag.name });
        reading.root_closed = reading.open.is_empty();
    } else {
        reading.open.push(tag.name);
    }
    Ok(tag.end)
}
