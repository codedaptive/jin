const VERDICTS: [&str; 6] = ["proven", "failed", "flaky", "no-tests", "hung", "broken"];

pub fn run_log_line_valid(line: &str) -> bool {
    let fields: Vec<&str> = line.split(' ').collect();
    if fields.iter().any(|field| field.is_empty()) {
        return false;
    }
    let [time, platform, verdict, rest @ ..] = fields.as_slice() else {
        return false;
    };
    time_valid(time) && platform_valid(platform) && VERDICTS.contains(verdict) && after_verdict_valid(rest)
}

fn after_verdict_valid(fields: &[&str]) -> bool {
    match fields {
        ["tests=uncounted", rest @ ..] => after_tests_valid(rest),
        [passed, failed, skipped, rest @ ..] => {
            count_valid(passed, "passed=")
                && count_valid(failed, "failed=")
                && count_valid(skipped, "skipped=")
                && after_tests_valid(rest)
        }
        _ => false,
    }
}

fn after_tests_valid(fields: &[&str]) -> bool {
    let (wall, cpu, code, commit, ccjin, receipt) = match fields {
        [wall, cpu, code, commit, ccjin, receipt] | [wall, cpu, code, commit, "+edits", ccjin, receipt] => {
            (wall, cpu, code, commit, ccjin, receipt)
        }
        _ => return false,
    };
    seconds_valid(wall, "wall=")
        && seconds_valid(cpu, "cpu=")
        && code.strip_prefix("code=").is_some_and(|hex| hex_valid(hex, 16))
        && commit.strip_prefix("commit=").is_some_and(|hex| hex == "-" || hex_valid(hex, 40) || hex_valid(hex, 64))
        && ccjin.strip_prefix("ccjin=").is_some_and(semver_valid)
        && receipt.strip_prefix("receipt=").is_some_and(|hex| hex_valid(hex, 16))
}

fn time_valid(field: &str) -> bool {
    field.len() == 20
        && field.bytes().enumerate().all(|(index, byte)| match index {
            4 | 7 => byte == b'-',
            10 => byte == b'T',
            13 | 16 => byte == b':',
            19 => byte == b'Z',
            _ => byte.is_ascii_digit(),
        })
}

fn platform_valid(field: &str) -> bool {
    !field.contains('=') && !field.starts_with('+')
}

fn count_valid(field: &str, prefix: &str) -> bool {
    field.strip_prefix(prefix).is_some_and(digits)
}

fn seconds_valid(field: &str, prefix: &str) -> bool {
    field.strip_prefix(prefix).is_some_and(|value| {
        value == "-" || {
            let (whole, fraction) = value.split_once('.').unwrap_or((value, "0"));
            digits(whole) && digits(fraction)
        }
    })
}

fn hex_valid(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn semver_valid(value: &str) -> bool {
    let (core, suffix) = match value.find(['-', '+']) {
        Some(at) => (&value[..at], Some(&value[at + 1..])),
        None => (value, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| digits(part))
        && suffix.is_none_or(|text| {
            !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
        })
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}
