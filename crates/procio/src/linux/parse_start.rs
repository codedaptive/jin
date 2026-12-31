const START_TIME: usize = 19;

pub(crate) fn parse_start(text: &str) -> Option<(bool, u64)> {
    let (_, fields) = text.rsplit_once(')')?;
    let fields: Vec<&str> = fields.split_whitespace().collect();
    let ticks = fields.get(START_TIME)?.parse().ok()?;
    Some((matches!(fields[0], "Z" | "X"), ticks))
}
