use cjin_rows::Row;
use cjin_runner::Chain;

pub(crate) struct Older<'a> {
    pub chain: &'a Chain,
    pub passed: &'a dyn Fn() -> Result<bool, String>,
    pub reaches: &'a dyn Fn(&Row) -> bool,
}

impl Older<'_> {
    pub(crate) fn holds(&self, rows: &[Row]) -> Result<bool, String> {
        let chain = match self.chain {
            Chain::NoChain => return Ok(true),
            Chain::CannotTell => return Ok(!(self.passed)()?),
            Chain::Rows(chain) => chain,
        };
        let mut lacking = chain.iter()
            .filter(|input| !rows.iter().any(|row| row.kind == input.kind && row.name == input.name))
            .peekable();
        Ok(lacking.peek().is_none() || (!lacking.any(self.reaches) && !(self.passed)()?))
    }
}
