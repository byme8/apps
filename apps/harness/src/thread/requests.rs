use super::Thread;
use super::permission::Asked;
use super::question::{Asking, Pick};
use super::sub_agents::run::Run;
use crate::server::command::Answer;
use crate::server::event::{PermissionRequest, QuestionRequest, Refused, ToolPatch};

pub trait Request {
    fn id(&self) -> u64;
    fn tool(&self) -> &str;
}

pub struct Open<T>(Vec<T>);

impl<T> Default for Open<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Request> Open<T> {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn count(&self) -> usize {
        self.0.len()
    }

    fn first_tool(&self) -> Option<&str> {
        self.0.first().map(T::tool)
    }

    fn of_tool(&self, tool: &str) -> Vec<&T> {
        self.0.iter().filter(|open| open.tool() == tool).collect()
    }

    fn find(&mut self, id: u64) -> Option<&mut T> {
        self.0.iter_mut().find(|open| open.id() == id)
    }

    fn open(&mut self, request: T) {
        let at = self.0.partition_point(|open| open.id() < request.id());
        self.0.insert(at, request);
    }

    fn close(&mut self, id: u64) -> Option<T> {
        let at = self.0.iter().position(|open| open.id() == id)?;
        Some(self.0.remove(at))
    }

    fn close_all(&mut self) -> Vec<T> {
        std::mem::take(&mut self.0)
    }
}

#[derive(Default)]
pub struct Answered {
    permissions: Open<Asked>,
    questions: Open<Asking>,
}

impl Answered {
    fn close(&mut self, id: u64) -> (Option<Asked>, Option<Asking>) {
        (self.permissions.close(id), self.questions.close(id))
    }
}

pub struct Requested<'a> {
    pub permissions: Vec<&'a Asked>,
    pub questions: Vec<&'a Asking>,
}

impl Requested<'_> {
    pub fn is_empty(&self) -> bool {
        self.permissions.is_empty() && self.questions.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asks {
    pub request: u64,
    pub is_permission: bool,
}

impl Thread {
    fn asks(&self) -> impl Iterator<Item = (Asks, &str)> {
        let asks = |request, is_permission| Asks {
            request,
            is_permission,
        };
        let permissions = self.permissions.0.iter();
        let permissions = permissions.map(move |asked| (asks(asked.id, true), asked.tool()));
        let questions = self.questions.0.iter();
        permissions.chain(questions.map(move |asking| (asks(asking.id, false), asking.tool())))
    }

    pub fn request_in(&self, run: &Run) -> Option<Asks> {
        let in_run = self.asks().filter(|(_, tool)| run.holds(tool));
        in_run.map(|(asks, _)| asks).min_by_key(|asks| asks.request)
    }

    pub fn any_request(&self) -> Option<Asks> {
        let all = self.asks().map(|(asks, _)| asks);
        all.min_by_key(|asks| asks.request)
    }

    pub fn permissions(&self) -> &Open<Asked> {
        &self.permissions
    }

    pub fn questions(&self) -> &Open<Asking> {
        &self.questions
    }

    pub fn open_requests(&self) -> usize {
        self.permissions.count() + self.questions.count()
    }

    pub fn requested(&self, tool: &str) -> Requested<'_> {
        Requested {
            permissions: self.permissions.of_tool(tool),
            questions: self.questions.of_tool(tool),
        }
    }

    pub fn first_request(&self) -> Option<usize> {
        let permission = self.permissions.first_tool();
        let tool = permission.or_else(|| self.questions.first_tool())?;
        self.transcript.tool_at(tool)
    }

    pub fn answer(&mut self, request: u64) -> bool {
        self.permissions.close(request).is_some_and(|asked| {
            let tool = asked.tool.clone();
            self.answered.permissions.open(asked);
            self.settled(&tool)
        })
    }

    pub fn pick(&mut self, request: u64, question: usize, pick: Pick) {
        if let Some(asking) = self.questions.find(request) {
            asking.pick(question, pick);
            self.transcript.touch_tool(&asking.tool);
        }
    }

    pub fn type_other(&mut self, request: u64, question: usize, typed: &str) {
        if let Some(asking) = self.questions.find(request) {
            asking.type_other(question, typed);
            self.transcript.touch_tool(&asking.tool);
        }
    }

    pub fn reply(&mut self, request: u64) -> Option<Vec<Answer>> {
        let answers = self.questions.find(request)?.answers()?;
        self.answer_question(request).then_some(answers)
    }

    pub fn answer_question(&mut self, request: u64) -> bool {
        self.questions.close(request).is_some_and(|asking| {
            let tool = asking.tool.clone();
            self.answered.questions.open(asking);
            self.settled(&tool)
        })
    }

    pub(super) fn request_closed(&mut self, request: u64) {
        self.answered.close(request);
        let permission = self.permissions.close(request).map(|asked| asked.tool);
        let question = self.questions.close(request).map(|asking| asking.tool);
        if let Some(tool) = permission.or(question) {
            self.settled(&tool);
        }
    }

    pub(super) fn request_answered(&mut self, request: u64, refused: Option<Refused>) {
        let (permission, question) = self.answered.close(request);
        let Some(refused) = refused else { return };
        let asked = permission.as_ref().map(|asked| asked.tool.clone());
        let Some(tool) = asked.or_else(|| Some(question.as_ref()?.tool.clone())) else {
            return;
        };
        let mut note = format!("Your answer was not accepted. {}", refused.message);
        if refused.still_open {
            if let Some(permission) = permission {
                self.permissions.open(permission);
            }
            if let Some(question) = question {
                self.questions.open(question);
            }
            self.state.wait();
            self.transcript.touch_tool(&tool);
            note.push_str(" Answer the request again.");
        }
        self.transcript.note(note);
    }

    pub(super) fn has_requests(&self) -> bool {
        !self.permissions.is_empty() || !self.questions.is_empty()
    }

    pub(super) fn ask_permission(&mut self, asked: PermissionRequest) {
        let tool = asked.tool.id.clone();
        if self.shows_request(asked.tool) {
            self.permissions.open(Asked {
                id: asked.request,
                tool,
                choices: asked.choices,
            });
        }
    }

    pub(super) fn ask_question(&mut self, asked: QuestionRequest) {
        let tool = asked.tool.id.clone();
        if self.shows_request(asked.tool) {
            self.questions
                .open(Asking::new(asked.request, tool, asked.questions));
        }
    }

    pub(super) fn close_requests(&mut self) {
        self.answered = Answered::default();
        let permissions = self.permissions.close_all();
        let questions = self.questions.close_all();
        let tools = permissions.into_iter().map(|asked| asked.tool);
        for tool in tools.chain(questions.into_iter().map(|asking| asking.tool)) {
            self.transcript.cancel_tool(&tool);
        }
        self.transcript.cancel_turn();
    }

    fn shows_request(&mut self, tool: ToolPatch) -> bool {
        self.transcript.tool(tool);
        if self.stopping {
            self.transcript.cancel_turn();
        } else {
            self.state.wait();
        }
        !self.stopping
    }

    fn settled(&mut self, tool: &str) -> bool {
        self.transcript.touch_tool(tool);
        if !self.has_requests() {
            self.state.resume();
        }
        true
    }
}
