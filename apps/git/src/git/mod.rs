pub mod batch;
pub mod binary;
pub mod changes;
pub mod clock;
pub mod cmd;
pub mod commit;
pub mod compare;
pub mod content;
pub mod file_changes;
pub mod file_list;
pub mod files;
pub mod flow;
pub mod flow_merge;
pub mod flow_plan;
pub mod folder_files;
pub mod history;
pub mod history_budget;
mod history_check;
pub mod history_compare;
mod history_git;
mod history_label;
mod history_paths;
mod history_read;
pub mod history_restore;
pub mod history_scan;
pub mod history_write;
pub mod identity;
pub mod log;
pub mod merge;
pub mod ops;
mod piped;
pub mod record;
pub mod refs;
pub mod repo;
pub mod search;
pub mod sides;
pub mod stage;
pub mod status;
pub mod watch;
pub mod workspace;
pub mod workspace_status;
pub mod worktree;

#[cfg(test)]
mod compare_tests;
#[cfg(test)]
mod flow_merge_tests;
#[cfg(test)]
mod history_restore_tests;
#[cfg(test)]
mod history_tests;
#[cfg(test)]
mod identity_tests;
#[cfg(test)]
mod log_tests;
#[cfg(test)]
mod merge_live_tests;
#[cfg(test)]
mod ops_tests;
#[cfg(test)]
mod refs_live_tests;
#[cfg(test)]
mod safety_tests;
#[cfg(test)]
mod stage_tests;
#[cfg(test)]
mod test_repo;
#[cfg(test)]
mod workspace_status_tests;
#[cfg(test)]
mod worktree_tests;
