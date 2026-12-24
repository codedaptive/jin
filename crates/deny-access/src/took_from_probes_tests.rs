// codechi:test zut
use std::io::{Error, ErrorKind, Result};

use crate::Took;

fn denied() -> Result<()> {
    Err(Error::from(ErrorKind::PermissionDenied))
}

fn not_found() -> Result<()> {
    Err(Error::from(ErrorKind::NotFound))
}

#[test]
fn from_probes() {
    let rows: Vec<(&str, Vec<Result<()>>, Took)> = vec![
        ("one denied", vec![denied()], Took::Denied),
        ("two denied", vec![denied(), denied()], Took::Denied),
        ("one read", vec![Ok(())], Took::StillReads),
        ("denied then read", vec![denied(), Ok(())], Took::StillReads),
        ("not found", vec![not_found()], Took::ProbeFailed(ErrorKind::NotFound)),
        ("denied then not found", vec![denied(), not_found()], Took::ProbeFailed(ErrorKind::NotFound)),
        ("nothing probed", vec![], Took::ProbeFailed(ErrorKind::InvalidInput)),
    ];
    for (label, probes, expected) in rows {
        assert_eq!(Took::from_probes(probes), expected, "{label}");
    }
}
