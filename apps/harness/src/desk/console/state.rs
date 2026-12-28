use super::phase::Phase;
use super::whys::Stand;
use crate::desk::Desk;
use crate::link::beside::console::{ConsoleState, OpenAsk, RunningTool};
use crate::list::model::title_of;
use crate::server::manual::{OpenRequest, OpenTool};
use crate::thread::{ThreadId, UNKNOWN_AGENT};

fn running(tool: &OpenTool) -> RunningTool {
    RunningTool {
        id: tool.id.clone(),
        title: tool.title.clone(),
        output: tool.output.clone(),
    }
}

fn asked(request: &OpenRequest) -> OpenAsk {
    OpenAsk {
        id: request.id.clone(),
        title: request.title.clone(),
        asked: request.asked.clone(),
    }
}

impl Desk {
    pub(super) fn stand(&self, thread: Option<ThreadId>) -> Stand<'_> {
        let played = self.console.played(thread);
        let talk = thread.and_then(|thread| self.talks.get(&thread));
        let phase = match (thread, talk) {
            (None, _) => Phase::NoThread,
            (Some(_), None) => Phase::Opening.while_starting(&self.server),
            (Some(_), Some(talk)) => {
                Phase::of(talk.thread.state(), played.has_opened, &self.server)
            }
        };
        Stand {
            phase,
            played,
            server: &self.server,
            takes_message: talk.is_some_and(|talk| talk.takes_message()),
        }
    }

    pub(super) fn state_by_hand(&self, thread: Option<ThreadId>) -> ConsoleState {
        let stand = self.stand(thread);
        let said = stand.said();
        let played = stand.played;
        ConsoleState {
            thread: thread.map(|thread| thread.0),
            thread_line: self.thread_line(thread),
            line: said.line,
            next: said.next,
            answer: played.answer.clone(),
            refused: played.refused.clone(),
            hint: stand.hint(),
            is_playing: played.state.scenario.is_some(),
            is_paused: played.state.paused,
            why: stand.whys(),
            tools: played.state.tools.iter().map(running).collect(),
            requests: played.state.requests.iter().map(asked).collect(),
        }
    }

    fn thread_line(&self, thread: Option<ThreadId>) -> Option<String> {
        let thread = thread?;
        let title = title_of(self.store.thread(thread)?);
        let agent = self.agent_played_in(thread);
        Some(format!("Thread: {title} \u{b7} {agent}"))
    }

    pub(super) fn agent_played_in(&self, thread: ThreadId) -> String {
        let record = self.store.thread(thread);
        let own = record.map(|record| record.harness.as_str());
        let mut harnesses = self.harnesses.iter();
        let agent = harnesses.find(|harness| Some(harness.id.as_str()) == own);
        agent.map_or(UNKNOWN_AGENT, |agent| &agent.name).to_string()
    }
}
