//! The repository: its worktree top, its id (the hash of its root commit), and the state of its paths.

mod blob_id;
mod git_line;
mod open_repo;
mod path_state;
mod platform;
mod repo;
mod tracked_paths;
pub use blob_id::blob_id;
pub use git_line::git_lines;
pub use open_repo::open_repo;
pub use path_state::{path_state, ABSENT, DIRECTORY};
pub use platform::platform;
pub use repo::Repo;
pub use tracked_paths::tracked_paths;
