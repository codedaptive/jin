use crate::Reason;

impl Reason {
    pub fn parse(text: &str) -> Option<Reason> {
        match text {
            "reported" => Some(Self::Reported),
            "limit" => Some(Self::Limit),
            "unclear" => Some(Self::Unclear),
            _ => {
                if let Some(rest) = text.strip_prefix("exit ") {
                    let code = rest.parse::<i32>().ok()?;
                    return (code.to_string() == rest).then_some(Self::Exit(code));
                }
                text.strip_prefix("signal ")
                    .filter(|name| !name.is_empty())
                    .map(|name| Self::Signal(name.to_owned()))
            }
        }
    }
}
