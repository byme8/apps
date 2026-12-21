use super::requests::Request;
use crate::server::event::Choice;

#[derive(Clone, Debug)]
pub struct Asked {
    pub id: u64,
    pub tool: String,
    pub choices: Vec<Choice>,
}

impl Request for Asked {
    fn id(&self) -> u64 {
        self.id
    }

    fn tool(&self) -> &str {
        &self.tool
    }
}
