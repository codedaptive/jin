//! The one procedure, over the Store, Ting, Repo and Runner interfaces: for a change and a level, each zone the change
//! touches is proved from its lowest level up, trusting a receipt that matches and still holds, running the tests the
//! change needs and writing the receipt when every test of a level holds; a level that does not hold blocks the levels
//! above it.
mod answer_of;
mod ask;
mod cases;
mod claimed;
mod declaration;
mod declaration_only;
mod dropped;
mod empty;
mod failing;
mod holds;
mod known;
mod level;
mod listing;
mod proved;
mod prove;
mod proven;
mod replacements;
mod scope;
mod select;
mod size;
mod spare;
mod stored;
mod world;
mod write;

pub use answer_of::answer_of;
pub use ask::Ask;
pub use claimed::{claimed_now, file_now, recorded, row_now};
pub use declaration::{comment_marker, declaration_line, PLACE};
pub use listing::{remember_listing, LISTING};
pub use proved::Proved;
pub use prove::prove;
pub use proven::proven;
pub use world::{Runners, World};
