/// The JSON object `text` with its top-level member `"key": <value>` and one comma next to it removed, every other
/// byte kept as it was: the member and the comma after it, or for the last member the comma before it, so the
/// rest's layout survives. Item 14 measures this as "the object as printed with `saved` left out". None when `text`
/// is not an object or has no such top-level member.
pub fn without_member(text: &str, key: &str) -> Option<String> {
    let b = text.as_bytes();
    let mut at = skip_ws(b, 0);
    if b.get(at) != Some(&b'{') || b.get(skip_ws(b, at + 1)) == Some(&b'}') {
        return None;
    }
    at += 1;
    // Where the previous member's value ended: the cut for a last member starts there, at its comma.
    let mut previous_end = None;
    loop {
        let start = skip_ws(b, at);
        let name_end = skip_string(b, start)?;
        let colon = skip_ws(b, name_end);
        if b.get(colon) != Some(&b':') {
            return None;
        }
        let end = skip_value(b, skip_ws(b, colon + 1))?;
        let after = skip_ws(b, end);
        let next = match b.get(after) {
            Some(b',') => Some(skip_ws(b, after + 1)),
            Some(b'}') => None,
            _ => return None,
        };
        if &text[start + 1..name_end - 1] == key {
            let (from, to) = match (next, previous_end) {
                (Some(next), _) => (start, next),
                (None, Some(previous)) => (previous, end),
                (None, None) => (start, end),
            };
            return Some(format!("{}{}", &text[..from], &text[to..]));
        }
        previous_end = Some(end);
        at = next?;
    }
}

fn skip_ws(b: &[u8], mut at: usize) -> usize {
    while matches!(b.get(at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

/// The index past the string that opens at `at`.
fn skip_string(b: &[u8], at: usize) -> Option<usize> {
    if b.get(at) != Some(&b'"') {
        return None;
    }
    let mut i = at + 1;
    loop {
        match b.get(i)? {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
}

/// The index past the value that starts at `at`: a string, a bracketed value (strings inside it may hold brackets),
/// or a bare number or word.
fn skip_value(b: &[u8], at: usize) -> Option<usize> {
    match b.get(at)? {
        b'"' => skip_string(b, at),
        b'{' | b'[' => {
            let (mut i, mut depth) = (at, 0usize);
            loop {
                match b.get(i)? {
                    b'"' => i = skip_string(b, i)? - 1,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(i + 1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        }
        _ => {
            let end = (at..b.len()).find(|&i| matches!(b[i], b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'));
            Some(end.unwrap_or(b.len())).filter(|&end| end > at)
        }
    }
}
