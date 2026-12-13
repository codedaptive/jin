//! Jin's database (spec section 10): one per repository per machine, opened through ccsrvlib's `ccsrv-db`.

mod all_observations;
mod all_registrations;
mod forget_test;
mod inventories_of;
mod open_store;
mod predicates;
mod recording;
mod save_finding;
mod save_inventory;
mod save_invocation;
mod save_run;
mod schema;
mod store_path;
mod tests_for_paths;
pub use all_observations::{all_observations, Observation};
pub use all_registrations::all_registrations;
pub use forget_test::forget_test;
pub use inventories_of::inventories_of;
pub use open_store::open_store;
pub use recording::{is_recorded, set_recorded};
pub use save_finding::save_finding;
pub use save_inventory::save_inventory;
pub use save_invocation::{save_invocation, Invocation};
pub use save_run::{save_run, SavedRun};
pub use schema::schema;
pub use store_path::store_path;
pub use tests_for_paths::tests_for_paths;
