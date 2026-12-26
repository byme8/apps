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
    transcript: Transcript,
}

impl Run {
    fn new(about: SubAgent, harness: &Arc<str>) -> Self {
        let mut transcript = Transcript::default();
        transcript.speak_for(harness);
        Self { about, transcript }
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

    fn did(&mut self, step: Step) {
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
    runs: BTreeMap<String, Run>,
    opened: Option<String>,
}

impl SubAgents {
    pub fn list(&self) -> &Arc<[SubAgent]> {
        &self.list
    }

    pub fn follow(&mut self, list: Vec<SubAgent>, harness: &Arc<str>) {
        for agent in &list {
            match self.runs.get_mut(&agent.id) {
                Some(run) => run.about.clone_from(agent),
                None => {
                    let run = Run::new(agent.clone(), harness);
                    self.runs.insert(agent.id.clone(), run);
                }
            }
        }
        self.list = list.into();
        self.drop_runs();
    }

    pub fn did(&mut self, id: &str, step: Step) {
        if let Some(run) = self.runs.get_mut(id) {
            run.did(step);
        }
    }

    pub fn stop(&mut self, at: u64) {
        if self.list.iter().any(SubAgent::is_working) {
            let agents = self.list.iter().cloned();
            self.list = agents.map(|agent| agent.stopped(at)).collect();
        }
        for run in self.runs.values_mut() {
            run.about = run.about.clone().stopped(at);
        }
    }

    pub fn open(&mut self, id: &str) -> bool {
        let has_run = self.runs.contains_key(id);
        if has_run {
            self.opened = Some(id.to_string());
            self.drop_runs();
        }
        has_run
    }

    pub fn leave(&mut self) {
        self.opened = None;
        self.drop_runs();
    }

    pub fn opened(&self) -> Option<&Run> {
        self.runs.get(self.opened.as_ref()?)
    }

    fn drop_runs(&mut self) {
        let Self { list, runs, opened } = self;
        let is_listed = |id: &String| list.iter().any(|agent| agent.id == *id);
        runs.retain(|id, _| opened.as_ref() == Some(id) || is_listed(id));
    }
}
