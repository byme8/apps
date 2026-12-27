use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;

use super::SubAgent;
use crate::server::event::{Chunk, PlanStep, ToolPatch, Update};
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

    pub fn entries(&self) -> &[Entry] {
        self.transcript.entries()
    }

    pub fn holds(&self, tool: &str) -> bool {
        self.transcript.tool_at(tool).is_some()
    }

    pub fn has_only_task(&self) -> bool {
        self.entries().iter().all(|entry| match &entry.content {
            Content::Text(text) => text.speaker == Speaker::User,
            Content::Tool(_) | Content::Plan(_) => false,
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
    opened: Option<String>,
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

    pub fn open(&mut self, id: &str) -> bool {
        let has_run = self.runs.contains_key(id);
        if has_run {
            self.opened = Some(id.to_string());
        }
        has_run
    }

    pub fn leave(&mut self) {
        self.opened = None;
    }

    pub fn opened(&self) -> Option<&Run> {
        self.runs.get(self.opened.as_ref()?)
    }

    pub(super) fn relist(&mut self) {
        let mut list: Vec<SubAgent> = self.runs.values().map(|run| run.about.clone()).collect();
        list.sort_by_key(|agent| agent.started);
        self.list = list.into();
    }
}
