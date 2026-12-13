//! Each case drives the installed command in its own disposable Git repository.

mod fixture;
mod project;
mod report;

use fixture::Repo;
use project::Language::{self, Python, Rust};

// Give each runner its own named test and deadline for the same contract.
macro_rules! both {
    ($name:ident, |$language:ident| $body:block) => {
        mod $name {
            use super::*;

            fn check($language: Language) $body

            #[test]
            fn rust() {
                check(Rust);
            }

            #[test]
            fn python() {
                check(Python);
            }
        }
    };
}

mod selection;

mod batches;
mod concurrency;
mod feedback;
mod graph;
mod identity;
mod runtime;
