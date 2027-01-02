use super::only::Only;
use crate::link::change::Change;
use crate::link::compose::message_box::{AgentCommand, Drag, FoundFiles, MessageBox};
use crate::link::compose::new_task::NewTask;
use crate::link::compose::options::Options;

#[derive(Default)]
pub struct Composing {
    pub message_box: MessageBox,
    pub options: Option<Options>,
    pub commands: Vec<AgentCommand>,
    pub found: Option<FoundFiles>,
    pub drag: Option<Drag>,
    pub new_task: Option<NewTask>,
}

#[derive(Default)]
pub struct Sent {
    message_box: Only<MessageBox>,
    options: Only<Option<Options>>,
    commands: Only<Vec<AgentCommand>>,
    found: Only<Option<FoundFiles>>,
    drag: Only<Option<Drag>>,
    new_task: Only<Option<NewTask>>,
}

impl Sent {
    pub fn changes(&mut self, now: &Composing) -> Vec<Change> {
        let message_box = self.message_box.changed(&now.message_box);
        let options = self.options.changed(&now.options);
        let commands = self.commands.changed(&now.commands);
        let found = self.found.changed(&now.found);
        let drag = self.drag.changed(&now.drag);
        let new_task = now.new_task.as_ref().map(NewTask::without_typed);
        let new_task = self.new_task.changed(&new_task);
        let changes = [
            message_box.map(|message_box| Change::MessageBox { message_box }),
            options.map(|options| Change::Options { options }),
            commands.map(|commands| Change::Commands { commands }),
            found.map(|found| Change::FoundFiles { found }),
            drag.map(|drag| Change::Drag { drag }),
            new_task.map(|_| Change::NewTask {
                task: Box::new(now.new_task.clone()),
            }),
        ];
        changes.into_iter().flatten().collect()
    }
}
