pub fn unowned_ms(wall: Option<i64>, own: impl IntoIterator<Item = Option<i64>>) -> Option<i64> {
    wall.map(|wall| own.into_iter().flatten().fold(wall, i64::saturating_sub).max(0))
}

#[cfg(test)]
#[path = "unowned_ms_tests.rs"]
mod tests;
