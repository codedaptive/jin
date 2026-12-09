/// Milliseconds covered by the spans `(started_ms, wall_seconds)`, each `[start, start + wall * 1000]`: overlapping
/// or touching spans count once, non-finite or negative walls are dropped; unrounded.
pub fn wall_union_ms(spans: &[(u64, f64)]) -> f64 {
    let mut spans: Vec<(f64, f64)> = spans
        .iter()
        .filter(|(_, wall)| wall.is_finite() && *wall >= 0.0)
        .map(|&(start, wall)| (start as f64, start as f64 + wall * 1000.0))
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut total_ms = 0.0;
    let mut open: Option<(f64, f64)> = None;
    for (start, end) in spans {
        open = match open {
            Some((s, e)) if start <= e => Some((s, e.max(end))),
            Some((s, e)) => {
                total_ms += e - s;
                Some((start, end))
            }
            None => Some((start, end)),
        };
    }
    total_ms + open.map_or(0.0, |(s, e)| e - s)
}
