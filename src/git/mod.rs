pub mod operations;

pub use operations::{
    commit_all, commit_existing_changes, config_exposed, init_repo, is_git_repo, run_git,
};
