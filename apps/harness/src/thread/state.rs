use crate::harness::NotReady;
use crate::server::event::Failure;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    NotReady(NotReady),
    SignIn(String),
    Folder(String),
    Agent(Failure),
    Disconnected(Failure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Starting,
    Idle,
    Working,
    Waiting,
    Failed(Problem),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retry {
    Connect,
    NewSession,
    Resume,
}

impl State {
    fn step(&mut self, from: State, to: State) -> bool {
        let possible = *self == from;
        if possible {
            *self = to;
        }
        possible
    }

    pub fn created(&mut self) -> bool {
        self.step(State::Starting, State::Idle)
    }

    pub fn send(&mut self) -> bool {
        self.step(State::Idle, State::Working)
    }

    pub fn wait(&mut self) -> bool {
        self.step(State::Working, State::Waiting)
    }

    pub fn resume(&mut self) -> bool {
        self.step(State::Waiting, State::Working)
    }

    pub fn turn_ended(&mut self) -> bool {
        self.resume();
        self.step(State::Working, State::Idle)
    }

    pub fn fail(&mut self, problem: Problem, session_ended: bool) {
        let replaces = match self {
            State::Starting | State::Working | State::Waiting => true,
            State::Idle => session_ended,
            State::Failed(Problem::NotReady(_) | Problem::Disconnected(_)) => false,
            State::Failed(_) => matches!(problem, Problem::Disconnected(_)),
        };
        if replaces {
            *self = State::Failed(problem);
        }
    }

    pub fn retry(&mut self, session_lives: bool) -> Option<Retry> {
        let State::Failed(problem) = self else {
            return None;
        };
        let retry = match problem {
            Problem::NotReady(_) | Problem::Disconnected(_) => Retry::Connect,
            Problem::SignIn(_) | Problem::Folder(_) | Problem::Agent(_) if session_lives => {
                Retry::Resume
            }
            Problem::SignIn(_) | Problem::Folder(_) | Problem::Agent(_) => Retry::NewSession,
        };
        *self = if retry == Retry::Resume {
            State::Idle
        } else {
            State::Starting
        };
        Some(retry)
    }
}
