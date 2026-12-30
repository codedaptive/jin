use crate::{PendingPublication, PendingRuns};

impl PendingRuns {
    pub fn publication_order(&self) -> impl Iterator<Item = PendingPublication> + '_ {
        let mut runs = self.batches.orders.iter().enumerate().peekable();
        let mut listings = self.listings.orders.iter().enumerate().peekable();
        std::iter::from_fn(move || {
            let run_next = match (runs.peek(), listings.peek()) {
                (Some((_, run)), Some((_, listing))) => run < listing,
                (run, _) => run.is_some(),
            };
            if run_next {
                runs.next().map(|(at, _)| PendingPublication::Run(at))
            } else {
                listings.next().map(|(at, _)| PendingPublication::Listing(at))
            }
        })
    }
}

#[cfg(test)]
#[path = "publication_order_tests.rs"]
mod tests;
