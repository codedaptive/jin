/// `raw` with its XML entity references replaced: the five named ones (`&lt;` `&gt;` `&amp;` `&quot;` `&apos;`)
/// and numeric ones (`&#65;`, `&#x41;`) that name a character other than NUL. Any other reference, or a `&` with no
/// `;` after it, is an error naming it, since a file that uses one is not well-formed.
pub(crate) fn decode_entities(raw: &str) -> Result<String, String> {
    let mut decoded = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        decoded.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let Some(semi) = after.find(';') else {
            let shown: String = rest[amp..].chars().take(12).collect();
            return Err(format!("a '&' with no ';' after it: {shown:?}"));
        };
        let entity = &after[..semi];
        decoded.push(entity_char(entity).ok_or_else(|| format!("unknown entity &{entity};"))?);
        rest = &after[semi + 1..];
    }
    decoded.push_str(rest);
    Ok(decoded)
}

/// The character one entity reference (the text between `&` and `;`) stands for.
fn entity_char(entity: &str) -> Option<char> {
    match entity {
        "lt" => Some('<'),
        "gt" => Some('>'),
        "amp" => Some('&'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let (digits, radix) = match entity.strip_prefix("#x") {
                Some(hex) => (hex, 16),
                None => (entity.strip_prefix('#')?, 10),
            };
            // from_str_radix takes a leading '+', which XML does not; only digits of the radix are allowed.
            if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
                return None;
            }
            // XML allows no NUL character, even written as a reference.
            u32::from_str_radix(digits, radix).ok().filter(|&code| code != 0).and_then(char::from_u32)
        }
    }
}
