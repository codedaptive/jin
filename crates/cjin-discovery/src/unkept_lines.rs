use crate::Refused;

pub fn unkept_lines(refused: &Refused) -> Vec<&str> {
    refused.unkept.iter().map(|(_, line, _)| line.as_str()).collect()
}
