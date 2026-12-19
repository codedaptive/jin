use std::time::Duration;

pub fn duration(text: &str) -> Option<Duration> {
    let mut seconds = 0u64;
    let mut digits = String::new();
    for c in text.chars() {
        match c {
            '0'..='9' => digits.push(c),
            'h' | 'm' | 's' if !digits.is_empty() => {
                let factor = match c {
                    'h' => 3600,
                    'm' => 60,
                    _ => 1,
                };
                seconds = seconds.checked_add(digits.parse::<u64>().ok()?.checked_mul(factor)?)?;
                digits.clear();
            }
            _ => return None,
        }
    }
    if !digits.is_empty() {
        seconds = seconds.checked_add(digits.parse().ok()?)?;
    }
    (seconds > 0).then(|| Duration::from_secs(seconds))
}
