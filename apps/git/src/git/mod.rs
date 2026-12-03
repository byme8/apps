pub mod changes;
pub mod clock;
pub mod cmd;
pub mod commit;
pub mod compare;
pub mod content;
pub mod log;
pub mod merge;
pub mod record;
pub mod refs;
pub mod repo;
pub mod search;
pub mod sides;

#[cfg(test)]
mod compare_tests;
#[cfg(test)]
mod log_tests;
#[cfg(test)]
mod merge_live_tests;
#[cfg(test)]
mod refs_live_tests;
#[cfg(test)]
mod safety_tests;
#[cfg(test)]
mod test_repo;
