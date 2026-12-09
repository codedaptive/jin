use std::io::BufRead;

use super::decode_entities::decode_entities;
use super::is_xml_name::is_xml_name;
use super::read_token::read_token;
use super::scan_open_tag::scan_open_tag;
use super::xml_event::XmlEvent;

/// What `xml_events` has read so far, and where its events go.
struct Reading<'a> {
    emit: &'a mut dyn FnMut(XmlEvent),
    open: Vec<String>,
    root_closed: bool,
    /// Whether any markup was read: a file with none is empty, or only white space, or an error already.
    markup: bool,
}

/// Reads `reader` as one XML document with exactly one root element, one token at a time (`read_token`), and gives
/// each of its events to `emit` in document order, holding only the token being read and the names of the elements
/// open. The prolog, other processing instructions, comments and `<!DOCTYPE ...>` are skipped. Anything not
/// well-formed is an error giving a short reason, with the byte offset where it was found when it has one; events
/// before it have been given already. A file with no markup, only white space or nothing, is `the results file is
/// empty`; a read that fails, or bytes that are not UTF-8, is `could not read the results file: <error>`.
pub(crate) fn xml_events(mut reader: impl BufRead, mut emit: impl FnMut(XmlEvent)) -> Result<(), String> {
    let mut reading = Reading { emit: &mut emit, open: Vec::new(), root_closed: false, markup: false };
    let unreadable = |error: &dyn std::fmt::Display| format!("could not read the results file: {error}");
    let mut token = Vec::new();
    let mut pos = 0;
    loop {
        read_token(&mut reader, &mut token).map_err(|error| unreadable(&error))?;
        if token.is_empty() {
            break;
        }
        let text = std::str::from_utf8(&token).map_err(|_| unreadable(&"stream did not contain valid UTF-8"))?;
        pos = if text.starts_with('<') { markup(text, pos, &mut reading)? } else { text_run(text, pos, &mut reading)? };
    }
    if let Some(name) = reading.open.last() {
        return Err(format!("unclosed tag <{name}> at the end of the file (byte {pos})"));
    }
    if !reading.markup {
        return Err("the results file is empty".to_string());
    }
    if !reading.root_closed {
        return Err("no root element".to_string());
    }
    Ok(())
}

/// Reads the text token `raw` at byte `pos`; gives the offset just past it.
fn text_run(raw: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    if raw.trim().is_empty() {
        return Ok(pos + raw.len());
    }
    if reading.open.is_empty() {
        return Err(format!("text outside the root element at byte {pos}"));
    }
    let decoded = decode_entities(raw).map_err(|reason| format!("{reason} at byte {pos}"))?;
    (reading.emit)(XmlEvent::Text(decoded));
    Ok(pos + raw.len())
}

/// Reads the markup token `tag` at byte `pos`; gives the offset just past it.
fn markup(tag: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    reading.markup = true;
    if tag.starts_with("<?") {
        return whole(tag, pos, "<?", "?>", "processing instruction");
    }
    if tag.starts_with("<!--") {
        return whole(tag, pos, "<!--", "-->", "comment");
    }
    if tag.starts_with("<![CDATA[") {
        return cdata(tag, pos, reading);
    }
    if tag.starts_with("<!") {
        return whole(tag, pos, "<!", ">", "declaration");
    }
    if tag.starts_with("</") {
        return close(tag, pos, reading);
    }
    open(tag, pos, reading)
}

/// The offset just past `tag` when it ends with `closer` after its `opener`; else it was cut off by the end of the
/// file.
fn whole(tag: &str, pos: usize, opener: &str, closer: &str, what: &str) -> Result<usize, String> {
    if tag.len() >= opener.len() + closer.len() && tag.ends_with(closer) {
        return Ok(pos + tag.len());
    }
    Err(format!("unterminated {what} at byte {pos}"))
}

fn cdata(tag: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    let end = whole(tag, pos, "<![CDATA[", "]]>", "CDATA section")?;
    if reading.open.is_empty() {
        return Err(format!("CDATA outside the root element at byte {pos}"));
    }
    (reading.emit)(XmlEvent::Text(tag["<![CDATA[".len()..tag.len() - "]]>".len()].to_string()));
    Ok(end)
}

fn close(tag: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    let end = whole(tag, pos, "</", ">", "close tag")?;
    let name = tag[2..tag.len() - 1].trim_end();
    if !is_xml_name(name) {
        return Err(format!("bad close tag name {name:?} at byte {pos}"));
    }
    match reading.open.pop() {
        None => Err(format!("close </{name}> with nothing open at byte {pos}")),
        Some(open) if open != name => Err(format!("mismatched close </{name}> for <{open}> at byte {pos}")),
        Some(_) => {
            reading.root_closed = reading.open.is_empty();
            (reading.emit)(XmlEvent::Close { name: name.to_string() });
            Ok(end)
        }
    }
}

fn open(tag: &str, pos: usize, reading: &mut Reading) -> Result<usize, String> {
    if reading.root_closed {
        return Err(format!("a second element after the root element at byte {pos}"));
    }
    let tag = scan_open_tag(tag, pos)?;
    (reading.emit)(XmlEvent::Open { name: tag.name.clone(), attrs: tag.attrs });
    if tag.self_closing {
        (reading.emit)(XmlEvent::Close { name: tag.name });
        reading.root_closed = reading.open.is_empty();
    } else {
        reading.open.push(tag.name);
    }
    Ok(tag.end)
}
