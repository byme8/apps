mod process;
mod shown;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use super::Desk;
use crate::guard::told::{EndedShell, Survivor};
use crate::server::command::Command;
use crate::server::event::Update;
use crate::server::work::{ShellLook, Task, TaskState};
use crate::thread::ThreadId;
use process::{Owner, Process};

#[derive(Default)]
struct Running {
    tasks: Vec<Task>,
    stopping: BTreeSet<String>,
    processes: Vec<Process>,
}

#[derive(Default)]
pub struct Background {
    owners: BTreeMap<i32, Owner>,
    survivors: Vec<Survivor>,
    threads: BTreeMap<ThreadId, Running>,
    removed: BTreeSet<ThreadId>,
}

fn now() -> u64 {
    let passed = SystemTime::now().duration_since(UNIX_EPOCH);
    passed.map_or(0, |passed| passed.as_millis() as u64)
}

impl Running {
    fn end_tasks(&mut self) {
        let now = now();
        for task in &mut self.tasks {
            if task.state == TaskState::Working {
                task.state = TaskState::Stopped;
                task.ended = Some(now);
            }
        }
        self.stopping.clear();
    }

    fn follow(&mut self, survivors: &[Survivor], look: impl Fn(i32) -> Option<ShellLook>) {
        let now = now();
        for process in &mut self.processes {
            if !survivors.iter().any(|survivor| process.is(survivor)) {
                process.end(now);
            }
        }
        for survivor in survivors {
            let is_known = self.processes.iter().any(|process| process.is(survivor));
            if let Some(look) = look(survivor.agent).filter(|_| !is_known) {
                self.processes.push(Process::of(survivor, &look));
            }
        }
    }

    fn forget_ended(&mut self) {
        self.tasks.retain(|task| task.state == TaskState::Working);
        self.processes.retain(Process::is_working);
    }

    fn is_working(&self) -> bool {
        let mut tasks = self.tasks.iter();
        tasks.any(|task| task.state == TaskState::Working)
            || self.processes.iter().any(Process::is_working)
    }
}

impl Background {
    pub fn works(&self, thread: ThreadId) -> bool {
        self.threads.get(&thread).is_some_and(Running::is_working)
    }

    pub fn working(&self) -> impl Iterator<Item = ThreadId> {
        let working = self.threads.iter();
        working
            .filter(|(_, running)| running.is_working())
            .map(|(thread, _)| *thread)
    }

    fn follow(&mut self) -> Vec<i32> {
        let mut found = process::by_thread(&self.survivors, &self.owners);
        let mut unwanted = Vec::new();
        for thread in &self.removed {
            let left = found.remove(thread).into_iter().flatten();
            unwanted.extend(left.map(|survivor| survivor.pid));
        }
        for thread in found.keys() {
            self.threads.entry(*thread).or_default();
        }
        let owners = &self.owners;
        let look = |agent| owners.get(&agent).map(|owner| owner.look.clone());
        for (thread, running) in &mut self.threads {
            running.follow(found.get(thread).map_or(&[], Vec::as_slice), look);
        }
        unwanted
    }

    pub fn agent_ended(&mut self, thread: ThreadId) {
        if let Some(running) = self.threads.get_mut(&thread) {
            running.end_tasks();
        }
    }

    pub fn server_ended(&mut self) {
        self.owners.clear();
        self.survivors.clear();
        self.follow();
        self.threads.values_mut().for_each(Running::end_tasks);
    }

    pub fn went_on(&mut self, thread: ThreadId) {
        if let Some(running) = self.threads.get_mut(&thread) {
            running.forget_ended();
        }
    }
}

impl Desk {
    pub(super) fn background_told(&mut self, thread: ThreadId, update: Update) {
        match update {
            Update::Tasks { list } => {
                self.with_thread(thread, |talk| talk.heed_runs(&list));
                let running = self.background.threads.entry(thread).or_default();
                let is_working = |id: &String| {
                    let mut tasks = list.iter();
                    tasks.any(|task| task.id == *id && task.state == TaskState::Working)
                };
                running.stopping.retain(is_working);
                running.tasks = list;
            }
            Update::Process { pid, look } => {
                self.background.owners.insert(pid, Owner { thread, look });
                self.follow_processes();
            }
            _ => {}
        }
    }

    pub(super) fn processes_told(&mut self, survivors: Vec<Survivor>) {
        self.background.survivors = survivors;
        self.follow_processes();
    }

    fn follow_processes(&mut self) {
        for pid in self.background.follow() {
            self.end_process(pid);
        }
    }

    fn end_process(&self, pid: i32) {
        if let Some(connection) = &self.connection {
            connection.send(Command::EndProcess { pid });
        }
    }

    pub(super) fn end_shells(&self, shells: Vec<EndedShell>) {
        if let Some(connection) = &self.connection {
            connection.send(Command::EndShells { shells });
        }
    }

    pub(super) fn stop_work(&mut self, thread: ThreadId, work: &str) {
        let Some(running) = self.background.threads.get_mut(&thread) else {
            return;
        };
        let mut processes = running.processes.iter_mut();
        if let Some(process) = processes.find(|process| process.id() == work) {
            if process.is_working() {
                process.is_stopping = true;
                let pid = process.pid;
                self.end_process(pid);
            }
            return;
        }
        let mut tasks = running.tasks.iter();
        let is_asked = |task: &Task| task.id == work && task.state == TaskState::Working;
        if tasks.any(is_asked)
            && let Some(connection) = &self.connection
        {
            running.stopping.insert(work.to_string());
            connection.send(Command::StopTask {
                thread,
                task: work.to_string(),
            });
        }
    }

    pub(super) fn task_kept(&mut self, thread: ThreadId, task: &str) {
        if let Some(running) = self.background.threads.get_mut(&thread) {
            running.stopping.remove(task);
        }
    }

    pub(super) fn end_background(&mut self, thread: ThreadId) {
        self.background.removed.insert(thread);
        self.background.threads.remove(&thread);
        self.follow_processes();
    }
}
