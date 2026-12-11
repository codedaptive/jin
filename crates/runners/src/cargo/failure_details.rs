use super::binary_header::binary_header;
use crate::text::RunLog;

/// A failing test's `(binary, name, place, message)`.
type Detail = (String, String, String, String);

/// A panic whose message is still being read, its place and message so far in `detail`. `quoted` is the older
/// format, whose message must reach its place to give a detail.
struct Open {
    detail: Detail,
    quoted: bool,
}

/// What a line does to an open panic: leaves it open, or ends it with its detail or, for a quoted message that
/// never reached its place, none.
enum Step {
    Open(Open),
    Done(Option<Detail>),
}

/// Each failing test's `(binary, name, place, message)` from the panic lines of `log`, colour stripped, in output
/// order, the place as the tool printed it (`read_exited` turns its `\` into `/` on Windows). The binary is the
/// section the panic is in, as `binary_header` opens them, empty before any: libtest's `---- name stdout ----`
/// sections follow their own binary's results, and nextest's
/// `--- STDERR: <binary-id> <name> ---` blocks, and its retries' `--- TRY <n> STDERR: <binary-id> <name> ---`
/// blocks, name theirs, so a test that failed more than once has a detail for each failed try, in try order.
/// Both panic formats are read: rustc's current
/// `thread 'name' panicked at src/x.rs:10:5:` with the message on the lines after it, up to a blank line or a line
/// starting `note:`, `---` or `stack backtrace:`, or another panic; and the older
/// `thread 'name' panicked at 'message', src/x.rs:10:5`, whose message may run over several lines. Either may carry
/// the thread id newer rustc prints after the name, as in `thread 'name' (200709960) panicked at src/x.rs:10:5:`.
/// A panic on the thread `main` or `<unnamed>` names no test and is left out. The log is read once, holding at
/// most one panic's message at a time: a line that ends a message, another panic's included, closes it.
pub(crate) fn failure_details(log: &RunLog<'_>) -> Vec<Detail> {
    let mut details = Vec::new();
    let mut binary = String::new();
    let mut open: Option<Open> = None;
    for line in log.plain_lines() {
        if let Some(panic) = open.take() {
            settle(read_on(panic, &line), &mut open, &mut details);
        }
        if let Some(header) = binary_header(&line) {
            binary = header;
            continue;
        }
        let Some((name, rest)) = panic_line(&line) else { continue };
        if name != "main" && name != "<unnamed>" {
            settle(opened(binary.clone(), name.to_string(), rest), &mut open, &mut details);
        }
    }
    details.extend(open.and_then(closed));
    details
}

/// Keeps a panic still open in `open`, or a finished one's detail in `details`.
fn settle(step: Step, open: &mut Option<Open>, details: &mut Vec<Detail>) {
    match step {
        Step::Open(panic) => *open = Some(panic),
        Step::Done(detail) => details.extend(detail),
    }
}

/// The panic of test `name` in `binary` that a panic line opens, `rest` being what follows `panicked at `. The
/// current format's place ends the line with a `:` (none without it), its message on the lines below; the older
/// format's quoted message is done here when the line holds its `', ` and the place.
fn opened(binary: String, name: String, rest: &str) -> Step {
    let Some(quoted) = rest.strip_prefix('\'') else {
        let place = rest.trim_end().strip_suffix(':');
        return match place {
            Some(place) => Step::Open(Open { detail: (binary, name, place.to_string(), String::new()), quoted: false }),
            None => Step::Done(None),
        };
    };
    match quoted.rsplit_once("', ") {
        Some((text, place)) => Step::Done(Some((binary, name, place.trim().to_string(), text.to_string()))),
        None => Step::Open(Open { detail: (binary, name, String::new(), quoted.trim_end().to_string()), quoted: true }),
    }
}

/// An open panic's next `line`. The current format's message is its lines, each trimmed at the end and joined by
/// `\n`. The older format's quoted message runs, over as many lines as it needs, to the last `', ` of a line, and
/// the place follows it.
fn read_on(mut open: Open, line: &str) -> Step {
    if ends_message(line) {
        return Step::Done(closed(open));
    }
    let message = &mut open.detail.3;
    if open.quoted {
        message.push('\n');
        if let Some((text, place)) = line.rsplit_once("', ") {
            message.push_str(text);
            open.detail.2 = place.trim().to_string();
            return Step::Done(Some(open.detail));
        }
    } else if !message.is_empty() {
        message.push('\n');
    }
    message.push_str(line.trim_end());
    Step::Open(open)
}

/// The detail of a panic whose message ended (at a line that ends it, or at the end of the log): the current
/// format's, with the lines read; none for a quoted message, which ended before its place.
fn closed(open: Open) -> Option<Detail> {
    (!open.quoted).then_some(open.detail)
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

/// A line that ends a panic's message.
fn ends_message(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty()
        || line.starts_with("note:")
        || line.starts_with("---")
        || line.starts_with("stack backtrace:")
        || panic_line(line).is_some()
}
