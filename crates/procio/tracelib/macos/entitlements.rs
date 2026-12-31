type Grants = (bool, bool);

pub(super) fn entitlements(kind: u32, bytes: &[u8]) -> Option<Grants> {
    match kind {
        5 => std::str::from_utf8(bytes).ok().and_then(xml),
        7 => der(bytes),
        _ => None,
    }
}

fn record(grants: &mut Grants, key: &str, value: bool) {
    match key {
        "com.apple.security.cs.allow-dyld-environment-variables" => grants.0 = value,
        "com.apple.security.cs.disable-library-validation" => grants.1 = value,
        _ => {}
    }
}

fn der(mut input: &[u8]) -> Option<Grants> {
    let mut app = field(&mut input, 0x70)?;
    field(&mut app, 2)?;
    let mut entries = field(&mut app, 0xb0)?;
    let mut grants = Grants::default();
    while !entries.is_empty() {
        let mut pair = field(&mut entries, 0x30)?;
        let key = std::str::from_utf8(field(&mut pair, 12)?).ok()?;
        let tag = *pair.first()?;
        let value = field(&mut pair, tag)?;
        if !pair.is_empty() || (tag == 1 && !matches!(value, [0] | [255])) { return None; }
        record(&mut grants, key, tag == 1 && value == [255]);
    }
    (input.is_empty() && app.is_empty()).then_some(grants)
}

fn field<'a>(input: &mut &'a [u8], tag: u8) -> Option<&'a [u8]> {
    let (&size, rest) = input.strip_prefix(&[tag])?.split_first()?;
    let (len, data) = match size {
        0..=127 => (usize::from(size), rest),
        129..=132 => {
            let (digits, data) = rest.split_at_checked(usize::from(size - 128))?;
            let len = digits.iter().fold(0usize, |n, b| (n << 8) | usize::from(*b));
            if digits.first() == Some(&0) || len < 128 { return None; }
            (len, data)
        }
        _ => return None,
    };
    let (value, tail) = data.split_at_checked(len)?;
    *input = tail;
    Some(value)
}

fn xml(mut s: &str) -> Option<Grants> {
    s = s.trim_start_matches('\u{feff}');
    if tag(&mut s)? != ("plist", false) { return None; }
    let ("dict", empty) = tag(&mut s)? else { return None };
    let mut grants = Grants::default();
    if !empty { container(&mut s, "dict", 0, &mut grants)?; }
    (tag(&mut s)? == ("/plist", false) && trivia(&mut s)?.is_empty()).then_some(grants)
}

fn container(s: &mut &str, name: &str, depth: u8, grants: &mut Grants) -> Option<()> {
    if depth > 64 { return None; }
    loop {
        let mut item = tag(s)?;
        if item == (if name == "dict" { "/dict" } else { "/array" }, false) { return Some(()); }
        let mut key = String::new();
        if name == "dict" {
            if item.0 != "key" { return None; }
            if !item.1 { key = text(s, "key")?; }
            item = tag(s)?;
        }
        value(s, item, depth, grants)?;
        if depth == 0 { record(grants, &key, item.0 == "true"); }
    }
}

fn value(s: &mut &str, item: (&str, bool), depth: u8, grants: &mut Grants) -> Option<()> {
    match item {
        ("true" | "false" | "dict" | "array", true) => {}
        (boolean @ ("true" | "false"), false) => {
            let (end, false) = raw_tag(s)? else { return None };
            if end.strip_prefix('/')? != boolean { return None; }
        }
        (child @ ("dict" | "array"), false) => container(s, child, depth + 1, grants)?,
        (scalar @ ("string" | "integer" | "data" | "date" | "real"), empty) => {
            if !empty { text(s, scalar)?; }
        }
        _ => return None,
    }
    Some(())
}

fn text(s: &mut &str, name: &str) -> Option<String> {
    let mut value = String::new();
    loop {
        let (part, rest) = s.split_at(s.find(['<', '&'])?);
        value.push_str(part);
        *s = rest;
        if let Some(comment) = s.strip_prefix("<!--") {
            *s = comment.split_once("-->")?.1;
        } else if let Some(entity) = s.strip_prefix('&') {
            let (code, tail) = entity.split_once(';')?;
            value.push(match code {
                "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'',
                _ => char::from_u32(match code.strip_prefix("#x") {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => code.strip_prefix('#')?.parse().ok()?,
                })?,
            });
            *s = tail;
        } else {
            let (end, empty) = tag(s)?;
            return (!empty && end.strip_prefix('/')? == name).then_some(value);
        }
    }
}

fn trivia<'a>(s: &mut &'a str) -> Option<&'a str> {
    loop {
        *s = s.trim_start();
        *s = if let Some(rest) = s.strip_prefix("<!--") { rest.split_once("-->")?.1 }
        else if let Some(rest) = s.strip_prefix("<?") { rest.split_once("?>")?.1 }
        else if let Some(rest) = s.strip_prefix("<!DOCTYPE") { rest.split_once('>')?.1 }
        else { return Some(*s); };
    }
}

fn tag<'a>(s: &mut &'a str) -> Option<(&'a str, bool)> {
    trivia(s)?;
    raw_tag(s)
}

fn raw_tag<'a>(s: &mut &'a str) -> Option<(&'a str, bool)> {
    let body = s.trim_start().strip_prefix('<')?;
    let name = body.get(..body.find(|c: char| c.is_ascii_whitespace() || c == '>')?)?;
    let name = name.strip_suffix('/').unwrap_or(name);
    let mut attrs = body.get(name.len()..)?;
    loop {
        let rest = attrs.trim_start();
        if let Some(tail) = rest.strip_prefix('>') { *s = tail; return Some((name, false)); }
        if let Some(tail) = rest.strip_prefix("/>") { *s = tail; return Some((name, true)); }
        if rest == attrs || name.starts_with('/') { return None; }
        let (attr, value) = rest.split_once('=')?;
        if !attr.trim_end().chars().all(|c| c.is_ascii_alphanumeric() || "_:-.".contains(c)) { return None; }
        let value = value.trim_start();
        let quote @ ('\'' | '"') = value.chars().next()? else { return None };
        attrs = value.get(1..)?.split_once(quote)?.1;
    }
}
