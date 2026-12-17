//! Constant-weight (Sperner) codes for counting whether a test uses 0, 1, or 2+ source files of its own zone.
//! Every source file gets a distinct subset of `weight` queries out of `len`: a test using 1 source appears in
//! exactly `weight` answers, while one using 2+ sources appears in strictly more than `weight` answers.

/// Query count (`len`) and hits per single source (`weight`) for a zone class of size up to `widest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CodePlan {
    pub len: usize,
    pub weight: usize,
}

impl CodePlan {
    /// Picks a compact constant-weight code with `C(len, weight) >= widest` that minimizes Ting call count while
    /// keeping weight small; individual smaller zones inside the class drop to a lower weight via `for_zone`.
    pub(crate) fn new(widest: usize) -> Self {
        if widest < 2 {
            return Self { len: 0, weight: 0 };
        }
        if widest <= 3 {
            return Self { len: widest, weight: 1 };
        }
        let weight = if widest <= 15 { 2 } else if widest <= 84 { 3 } else if widest <= 3876 { 4 } else { 5 };
        let mut len = weight + 1;
        while choose(len, weight) < widest as u128 {
            len += 1;
        }
        Self { len, weight }
    }

    /// Smallest constant-weight code of length `self.len` that fits `n` sources: smaller zones in a wide class drop
    /// to weight 1 or 2, sending each of their source files to Ting far fewer times without adding calls.
    pub(crate) fn for_zone(&self, n: usize) -> Self {
        if n < 2 || self.len == 0 {
            return Self { len: self.len, weight: 0 };
        }
        for w in 1..=self.weight {
            if choose(self.len, w) >= n as u128 {
                return Self { len: self.len, weight: w };
            }
        }
        *self
    }

    /// Assigns each of `0..n` to `self.weight` distinct buckets out of `0..self.len` in colex order, so smaller
    /// zones populate only the lowest buckets and leave higher buckets empty.
    pub(crate) fn buckets(&self, n: usize) -> Vec<Vec<usize>> {
        let mut out = vec![Vec::new(); self.len];
        if n == 0 || self.weight == 0 || self.len == 0 {
            return out;
        }
        let mut comb: Vec<usize> = (0..self.weight).collect();
        for item in 0..n {
            for &bit in &comb {
                out[bit].push(item);
            }
            if item + 1 == n {
                break;
            }
            let pos = (0..self.weight).find(|&i| i + 1 == self.weight || comb[i] + 1 < comb[i + 1]).unwrap_or(0);
            comb[pos] += 1;
            for (j, slot) in comb.iter_mut().take(pos).enumerate() {
                *slot = j;
            }
        }
        out
    }
}

fn choose(n: usize, k: usize) -> u128 {
    let k = k.min(n.saturating_sub(k));
    let mut acc: u128 = 1;
    for i in 0..k {
        acc = acc.saturating_mul((n - i) as u128) / (i + 1) as u128;
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::CodePlan;
    use std::collections::BTreeSet;

    #[test]
    fn single_and_pair_sources_are_always_separated() {
        for n in [2, 3, 6, 15, 36, 37, 120, 500, 1700] {
            let plan = CodePlan::new(n);
            let buckets = plan.buckets(n);
            assert_eq!(buckets.len(), plan.len);
            let mut codes: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
            for (q, items) in buckets.iter().enumerate() {
                for &i in items {
                    codes[i].insert(q);
                }
            }
            for code in &codes {
                assert_eq!(code.len(), plan.weight, "n={n}");
            }
            let unique: BTreeSet<&BTreeSet<usize>> = codes.iter().collect();
            assert_eq!(unique.len(), n, "duplicate codeword for n={n}");
            // Any union of two distinct weight-k sets has size >= k + 1.
            for i in 0..n.min(40) {
                for j in (i + 1)..n.min(40) {
                    let union: BTreeSet<usize> = codes[i].union(&codes[j]).copied().collect();
                    assert!(union.len() > plan.weight, "pair ({i},{j}) collided for n={n}");
                }
            }
            // A smaller zone inside the same class uses a smaller weight with the same query length.
            let sub = plan.for_zone(n.min(10));
            assert_eq!(sub.len, plan.len);
            assert!(sub.weight <= plan.weight);
            let sb = sub.buckets(n.min(10));
            let mut sc: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n.min(10)];
            for (q, items) in sb.iter().enumerate() {
                for &i in items {
                    sc[i].insert(q);
                }
            }
            assert_eq!(sc.iter().collect::<BTreeSet<_>>().len(), n.min(10));
            assert!(sc.iter().all(|c| c.len() == sub.weight));
        }
    }
}
