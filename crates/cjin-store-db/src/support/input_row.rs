use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_rows::Row;

pub(crate) fn input_row(row: &StorageRow) -> Result<(Row, usize), String> {
    let [kind, name, hash] = ["kind", "name", "hash"].map(|column| row.text_in(column, column));
    let position = row.int_in("position", "position").and_then(|value| {
        usize::try_from(value).map_err(|_| "its position cannot be read".to_owned())
    });
    match (kind, name, hash, position) {
        (Ok(kind), Ok(name), Ok(hash), Ok(position)) => Ok((Row::new(kind, name, hash), position)),
        (kind, name, hash, position) => Err([kind.err(), name.err(), hash.err(), position.err()]
            .into_iter().flatten().collect::<Vec<_>>().join("; ")),
    }
}

#[cfg(test)]
#[path = "input_row_tests.rs"]
mod tests;
