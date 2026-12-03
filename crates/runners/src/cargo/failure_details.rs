use super::binary_header::binary_header;

/// Each failing test's `(binary, name, place, message)` from the panic lines of colour-free cargo output, in
/// output order. The binary is the section the panic is in, as `binary_header` opens them, empty before any:
/// libtest's `---- name stdout ----` sections follow their own binary's results, and nextest's
/// `--- STDERR: <binary-id> <name> ---` blocks, and its retries' `--- TRY <n> STDERR: <binary-id> <name> ---`
/// blocks, name theirs, so a test that failed more than once has a detail for each failed try, in try order.
/// Both panic formats are read: rustc's current
/// `thread 'name' panicked at src/x.rs:10:5:` with the message on the lines after it, up to a blank line or a line
/// starting `note:`, `---` or `stack backtrace:`, or another panic; and the older
/// `thread 'name' panicked at 'message', src/x.rs:10:5`, whose message may run over several lines. Either may carry
/// the thread id newer rustc prints after the name, as in `thread 'name' (200709960) panicked at src/x.rs:10:5:`.
/// A panic on the thread `main` or `<unnamed>` names no test and is left out.
pub(crate) fn failure_details(plain: &str) -> Vec<(String, String, String, String)> {
    let lines: Vec<&str> = plain.lines().collect();
    let mut details = Vec::new();
    let mut binary = String::new();
    for (index, line) in lines.iter().enumerate() {
        if let Some(header) = binary_header(line) {
            binary = header;
            continue;
        }
        let Some((name, rest)) = panic_line(line) else { continue };
        if name == "main" || name == "<unnamed>" {
            continue;
        }
        let following = &lines[index + 1..];
        let found = match rest.strip_prefix('\'') {
            Some(quoted) => quoted_message(quoted, following),
            None => message_below(rest, following),
        };
        if let Some((place, message)) = found {
            details.push((binary.clone(), name.to_string(), place, message));
        }
    }
    details
}

/// The thread name and what follows `panicked at `, for a panic line: `thread 'name' panicked at ` or, with the
/// thread id, `thread 'name' (12345) panicked at `. An id that is not all digits, or any other text between the
/// name and `panicked at`, is not a panic line.
fn panic_line(line: &str) -> Option<(&str, &str)> {
    let (name, after) = line.trim().strip_prefix("thread '")?.split_once("' ")?;
    let rest = match after.strip_prefix('(') {
        Some(id) => {
            let (digits, rest) = id.split_once(") panicked at ")?;
            (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())).then_some(rest)?
        }
        None => after.strip_prefix("panicked at ")?,
    };
    Some((name, rest))
}

/// The current format: the place ends the panic line with a `:`, and the message is the lines below it.
fn message_below(rest: &str, following: &[&str]) -> Option<(String, String)> {
    let place = rest.trim_end().strip_suffix(':')?;
    let message: Vec<&str> =
        following.iter().take_while(|line| !ends_message(line)).map(|line| line.trim_end()).collect();
    Some((place.to_string(), message.join("\n")))
}

/// The older format: the quoted message runs, over as many lines as it needs, to the last `', ` of a line, and
/// the place follows it. None when the message ends before a place is found.
fn quoted_message(quoted: &str, following: &[&str]) -> Option<(String, String)> {
    let mut message = String::new();
    for (index, line) in std::iter::once(quoted).chain(following.iter().copied()).enumerate() {
        if index > 0 {
            if ends_message(line) {
                return None;
            }
            message.push('\n');
        }
        if let Some((text, place)) = line.rsplit_once("', ") {
            message.push_str(text);
            return Some((place.trim().to_string(), message));
        }
        message.push_str(line.trim_end());
    }
    None
}

/// A line that ends a panic's message.
fn ends_message(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty()
        || line.starts_with("note:")
        || line.starts_with("---")
        || line.starts_with("stack backtrace:")
        || panic_line(line).is_some()
}
