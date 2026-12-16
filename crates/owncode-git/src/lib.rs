//! Git CLI integration (status, diffs, worktrees, invisible checkpoints) and GitHub workflows.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Internal Git ref namespace used for invisible 1-click turn checkpoints.
/// Never touches `git stash`, `git log`, or user `pre-commit` hooks.
pub const CHECKPOINT_REF_PREFIX: &str = "refs/owncode/checkpoints/";

/// Workspace isolation mode chosen for a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeMode {
    /// Operate directly inside the active repository checkout (default).
    #[default]
    InPlace,
    /// Isolate the session inside a dedicated `git worktree`.
    IsolatedWorktree,
}

/// Errors produced by Git operations.
#[derive(Debug, Error)]
pub enum GitError {
    #[error("git executable was not found on PATH")]
    GitNotFound,
    #[error("path is not inside a Git repository: {path}")]
    NotARepository { path: String },
}
