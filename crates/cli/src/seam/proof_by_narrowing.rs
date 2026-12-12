use receipts::{LocalProof, Narrowing};

pub(crate) fn proof_by_narrowing(
    mut base: LocalProof,
    plain: &Narrowing,
    reads: Vec<(Narrowing, Vec<String>, LocalProof)>,
) -> (LocalProof, Vec<Narrowing>) {
    let mut narrowings = vec![plain.clone(); base.proof.checks.len()];
    for (narrowing, ids, read) in reads {
        for ((check, standing), local_proof) in read.proof.checks.into_iter().zip(read.standings).zip(read.local) {
            let at = base.proof.checks.iter().position(|mine| mine.check == check.check);
            if let Some(at) = at.filter(|_| ids.contains(&check.check)) {
                base.local[at] = local_proof;
                (base.proof.checks[at], base.standings[at], narrowings[at]) = (check, standing, narrowing.clone());
            }
        }
    }
    (base, narrowings)
}
