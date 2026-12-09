//! The lookup's test fixtures.

#[path = "fixture_base.rs"]
mod fixture_base;
#[path = "fixture_key.rs"]
mod fixture_key;
#[path = "fixture_reach.rs"]
mod fixture_reach;
#[path = "fixture_receipt.rs"]
mod fixture_receipt;
#[path = "fixture_stored.rs"]
mod fixture_stored;

pub(super) use fixture_base::fixture_base;
pub(super) use fixture_key::fixture_key;
pub(super) use fixture_reach::fixture_reach;
pub(super) use fixture_receipt::fixture_receipt;
pub(super) use fixture_stored::fixture_stored;
