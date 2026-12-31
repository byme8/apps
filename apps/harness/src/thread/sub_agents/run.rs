use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;

use super::SubAgent;
use crate::server::event::{Chunk, PlanStep, ToolPatch, Update};
use crate::thread::tool_call::run::WorkerRun;
use crate::thread::transcript::{Content, Entry, Speaker, Transcript};

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum Step {
    Asked { text: String },
    Text(Chunk),
    Thought(Chunk),
    Tool(ToolPatch),
    Plan(Vec<PlanStep>),
}

pub struct Run {
    pub about: SubAgent,
    pub(super) harness: Arc<str>,
    pub(super) transcript: Transcript,
    pub(super) is_unsaved: bool,
}

impl Run {
    fn new(about: SubAgent, harness: &Arc<str>) -> Self {
        let mut transcript = Transcript::default();
        transcript.speak_for(harness);
        Self {
            about,
            harness: harness.clone(),
            transcript,
            is_unsaved: true,
        }
    }

    pub fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    pub fn entries(&self) -> &[Entry] {
        self.transcript.entries()
    }

    pub fn holds(&self, tool: &str) -> bool {
        self.transcript.tool_at(tool).is_some()
    }

    pub fn has_only_task(&self) -> bool {
        self.entries().iter().all(|entry| match &entry.content {
            Content::Text(text) => text.speaker == Speaker::User,
            Content::Tool(_) | Content::Plan(_) | Content::Page(_) => false,
        })
    }

    pub(super) fn tell(&mut self, about: SubAgent) {
        if self.about != about {
            self.about = about;
            self.is_unsaved = true;
        }
    }

    fn did(&mut self, step: Step) {
        self.is_unsaved = true;
        let update = match step {
            Step::Asked { text } => return self.transcript.ask(text),
            Step::Text(chunk) => Update::Text(chunk),
            Step::Thought(chunk) => Update::Thought(chunk),
            Step::Tool(patch) => Update::Tool(patch),
            Step::Plan(steps) => Update::Plan(steps),
        };
        self.transcript.take(update);
    }
}

#[derive(Default)]
pub struct SubAgents {
    list: Arc<[SubAgent]>,
    pub(super) runs: BTreeMap<String, Run>,
}

impl SubAgents {
    pub fn list(&self) -> &Arc<[SubAgent]> {
        &self.list
    }

    pub fn follow(&mut self, list: Vec<SubAgent>, harness: &Arc<str>) {
        self.stop_unlisted(&list);
        for agent in list {
            match self.runs.get_mut(&agent.id) {
                Some(run) => run.tell(agent),
                None => {
                    self.runs.insert(agent.id.clone(), Run::new(agent, harness));
                }
            }
        }
        self.relist();
    }

    pub fn did(&mut self, id: &str, step: Step) {
        if let Some(run) = self.runs.get_mut(id) {
            run.did(step);
        }
    }

    pub fn stop(&mut self) {
        self.stop_unlisted(&[]);
        self.relist();
    }

    pub fn run(&self, id: &str) -> Option<&Run> {
        self.runs.get(id)
    }

    pub fn worker_run(&self, id: &str) -> Option<&WorkerRun> {
        let mut runs = self.runs.values();
        runs.find_map(|run| run.transcript.worker_run(id))
    }

    pub fn redraw(&mut self, id: &str, tool: &str) {
        if let Some(run) = self.runs.get_mut(id) {
            run.transcript.touch_tool(tool);
        }
    }

    pub(super) fn relist(&mut self) {
        let mut list: Vec<SubAgent> = self.runs.values().map(|run| run.about.clone()).collect();
        list.sort_by_key(|agent| agent.started);
        self.list = list.into();
    }
}
