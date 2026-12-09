//! `read_token`: the next token of a JUnit results file, read as the file streams, for `xml_events`.
//!
//! Proved by `read_junit_tests.rs`, which reads files through it whole and a few bytes at a time.
//!
//! It holds one token at a time, never the file. A text run or a CDATA section is one token, however long, so the
//! largest text run (and its decoded copy, held with its testcase's events) is what one testcase costs.

use std::io::{self, BufRead};

/// Reads the next token of an XML file from `reader` into `token`, emptied first; an empty token is the end of the
/// file. A token is text up to the next `<`, or markup from its `<` through the `>` that ends it: `?>` for a
/// processing instruction, `-->` for a comment, `]]>` for a CDATA section, the first `>` for a declaration or a
/// close tag, and the first `>` outside a quoted value for an open tag. Markup cut off by the end of the file is
/// the rest of the file. Only the one token is held, never the file.
pub(crate) fn read_token(reader: &mut impl BufRead, token: &mut Vec<u8>) -> io::Result<()> {
    token.clear();
    match reader.fill_buf()?.first().copied() {
        None => Ok(()),
        Some(b'<') => {
            while reader.read_until(b'>', token)? > 0 && !markup_ends(token) {}
            Ok(())
        }
        Some(_) => text(reader, token),
    }
}

/// Reads text up to, not including, the next `<` or the end of the file.
fn text(reader: &mut impl BufRead, token: &mut Vec<u8>) -> io::Result<()> {
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return Ok(());
        }
        let (len, ended) = buf.iter().position(|&byte| byte == b'<').map_or((buf.len(), false), |at| (at, true));
        token.extend_from_slice(&buf[..len]);
        reader.consume(len);
        if ended {
            return Ok(());
        }
    }
}

/// Whether `token`, markup read through a `>` or to the end of the file, is whole. A closer counts only after the
/// whole opener, so `<!-->` is not yet a comment's end. The openers hold no `>`, so the first `>` read is enough
/// to tell them apart.
fn markup_ends(token: &[u8]) -> bool {
    let closed = |opener: &[u8], closer: &[u8]| token.len() >= opener.len() + closer.len() && token.ends_with(closer);
    if token.starts_with(b"<?") {
        return closed(b"<?", b"?>");
    }
    if token.starts_with(b"<!--") {
        return closed(b"<!--", b"-->");
    }
    if token.starts_with(b"<![CDATA[") {
        return closed(b"<![CDATA[", b"]]>");
    }
    if token.starts_with(b"<!") || token.starts_with(b"</") {
        return true;
    }
    !in_quotes(token)
}

/// Whether an open tag's text ends inside a quoted value: a `"` or `'` opens one and the same character closes it.
/// A quote where no value may start makes the tag one `scan_open_tag` refuses at or before that quote, so the tag
/// read on past it gives the same refusal.
fn in_quotes(tag: &[u8]) -> bool {
    let mut quote = None;
    for &byte in tag {
        match quote {
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            Some(open) if byte == open => quote = None,
            _ => {}
        }
    }
    quote.is_some()
}
