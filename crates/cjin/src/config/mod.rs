//! `jin.toml`: each runner's kind, discovery roots and commands, and the repository's declarations.

mod feedback_config;
mod jin_config;
mod load_config;
mod runner_config;
pub use feedback_config::FeedbackConfig;
pub use jin_config::JinConfig;
pub use load_config::{config_from_text, load_config};
pub use runner_config::RunnerConfig;
