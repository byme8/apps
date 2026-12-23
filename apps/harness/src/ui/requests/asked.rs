use crate::thread::Thread;
use crate::thread::permission::Asked;
use crate::thread::question::Asking;
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::Content;

pub enum Ask<'a> {
    Permission(&'a Asked),
    Questions(&'a Asking),
}

pub struct Open<'a> {
    pub tool: &'a ToolCall,
    pub ask: Ask<'a>,
}

impl Open<'_> {
    pub fn id(&self) -> u64 {
        match self.ask {
            Ask::Permission(asked) => asked.id,
            Ask::Questions(asking) => asking.id,
        }
    }
}

pub fn of(thread: &Thread) -> Vec<Open<'_>> {
    if thread.permissions().is_empty() && thread.questions().is_empty() {
        return Vec::new();
    }
    let mut open = Vec::new();
    for entry in thread.transcript().entries() {
        let Content::Tool(tool) = &entry.content else {
            continue;
        };
        let asked = thread.requested(&tool.id);
        let permissions = asked.permissions.into_iter().map(Ask::Permission);
        let questions = asked.questions.into_iter().map(Ask::Questions);
        open.extend(permissions.chain(questions).map(|ask| Open { tool, ask }));
    }
    open.sort_by_key(Open::id);
    open
}

pub fn first(thread: &Thread) -> Option<u64> {
    let entry = thread.transcript().entries().get(thread.first_request()?)?;
    let Content::Tool(tool) = &entry.content else {
        return None;
    };
    let asked = thread.requested(&tool.id);
    let permission = asked.permissions.first().map(|asked| asked.id);
    permission.or_else(|| Some(asked.questions.first()?.id))
}
