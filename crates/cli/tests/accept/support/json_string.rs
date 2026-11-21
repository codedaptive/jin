/// Reads the JSON string whose opening quote is at `bytes[at]`: its text, and the index just past its closing quote.
/// Every escape JSON has is read, \uXXXX surrogate pairs included. The error names the byte where reading stopped.
pub(super) fn json_string(bytes: &[u8], at: usize) -> Result<(String, usize), String> {
    let mut reader = StringReader { bytes, at: at + 1, out: Vec::new() };
    loop {
        let byte = reader.next("unterminated string")?;
        match byte {
            b'"' => {
                let end = reader.at;
                let text = String::from_utf8(reader.out).map_err(|_| format!("string is not UTF-8 at byte {end}"))?;
                return Ok((text, end));
            }
            b'\\' => reader.escape()?,
            _ => reader.out.push(byte),
        }
    }
}

struct StringReader<'a> {
    bytes: &'a [u8],
    at: usize,
    out: Vec<u8>,
}

impl StringReader<'_> {
    fn error(&self, what: &str) -> String {
        format!("{what} at byte {}", self.at)
    }

    fn next(&mut self, missing: &str) -> Result<u8, String> {
        let byte = self.bytes.get(self.at).copied().ok_or_else(|| self.error(missing))?;
        self.at += 1;
        Ok(byte)
    }

    fn escape(&mut self) -> Result<(), String> {
        let ch = match self.next("unterminated escape")? {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => self.unicode()?,
            _ => return Err(self.error("bad escape")),
        };
        self.out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        Ok(())
    }

    /// The four hex digits after \u, and the low half after them when they are a high surrogate.
    fn unicode(&mut self) -> Result<char, String> {
        let high = self.hex4()?;
        if !(0xD800..0xDC00).contains(&high) {
            return char::from_u32(high).ok_or_else(|| self.error("bad \\u escape"));
        }
        if !self.bytes[self.at..].starts_with(b"\\u") {
            return Err(self.error("lone surrogate"));
        }
        self.at += 2;
        let low = self.hex4()?;
        if !(0xDC00..0xE000).contains(&low) {
            return Err(self.error("bad surrogate pair"));
        }
        let scalar = 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00);
        char::from_u32(scalar).ok_or_else(|| self.error("bad surrogate pair"))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self.bytes.get(self.at..self.at + 4).ok_or_else(|| self.error("short \\u escape"))?;
        let text = std::str::from_utf8(digits).map_err(|_| self.error("bad \\u escape"))?;
        let value = u32::from_str_radix(text, 16).map_err(|_| self.error("bad \\u escape"))?;
        self.at += 4;
        Ok(value)
    }
}
