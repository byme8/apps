use std::cmp::Reverse;

use super::process::Process;
use super::{Background, Running};
use crate::link::around::details::{RunState, Work, WorkKind};
use crate::server::work::{Task, TaskKind, TaskState};
use crate::thread::ThreadId;

fn state(state: TaskState) -> RunState {
    match state {
        TaskState::Working => RunState::Working,
        TaskState::Done => RunState::Done,
        TaskState::Failed => RunState::Failed,
        TaskState::Stopped => RunState::Stopped,
        TaskState::Ended => RunState::Ended,
    }
}

fn line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn of_task(task: &Task, is_stopping: bool) -> Work {
    Work {
        id: task.id.clone(),
        kind: match task.kind {
            TaskKind::Command => WorkKind::Command,
            TaskKind::Monitor => WorkKind::Monitor,
            TaskKind::Worker => WorkKind::Worker,
        },
        name: line(&task.name),
        command: task.command.clone(),
        agent: task.agent.clone(),
        state: state(task.state),
        started: task.started,
        ended: task.ended,
        until: task.until,
        is_stopping,
    }
}

fn of_process(process: &Process) -> Work {
    Work {
        id: process.id(),
        kind: WorkKind::Process,
        name: line(&process.name),
        command: process.from.clone(),
        agent: None,
        state: state(process.state),
        started: process.started,
        ended: process.ended,
        until: None,
        is_stopping: process.is_stopping && process.is_working(),
    }
}

const LONGEST_NAME: usize = 80;

impl Background {
    pub fn tasks_of(&self, thread: ThreadId) -> Vec<String> {
        let running = self.threads.get(&thread);
        let tasks = running.into_iter().flat_map(|running| &running.tasks);
        tasks
            .filter(|task| task.state == TaskState::Working)
            .map(|task| line(&task.name).chars().take(LONGEST_NAME).collect())
            .collect()
    }
}

impl Running {
    fn shown(&self) -> Vec<Work> {
        let tasks = self.tasks.iter();
        let tasks = tasks.map(|task| of_task(task, self.stopping.contains(&task.id)));
        let all = tasks.chain(self.processes.iter().map(of_process));
        let (mut working, mut ended): (Vec<Work>, Vec<Work>) =
            all.partition(|work| work.state == RunState::Working);
        working.sort_by_key(|work| work.started);
        ended.sort_by_key(|work| Reverse(work.ended));
        working.extend(ended);
        working
    }
}

impl Background {
    pub fn shown(&self, thread: ThreadId) -> Vec<Work> {
        self.threads
            .get(&thread)
            .map_or_else(Vec::new, Running::shown)
    }
}
