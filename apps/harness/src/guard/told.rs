use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Survivor {
    pub pid: i32,
    pub started: u64,
    pub name: String,
    pub arguments: Vec<String>,
    pub agent: i32,
    pub shell: i32,
    pub shell_arguments: Vec<String>,
    pub is_shell: bool,
}
