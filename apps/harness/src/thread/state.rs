use crate::harness::NotReady;
use crate::server::event::Failure;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    NotReady(NotReady),
    SignIn(String),
    Folder(String),
    Gone(String),
    Agent(Failure),
    Disconnected(Failure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Closed,
    Loading,
    Idle,
    Working,
    Waiting,
    Failed(Problem),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retry {
    Connect,
    Open,
    GoOn,
}

impl State {
    fn step(&mut self, from: State, to: State) -> bool {
        let possible = *self == from;
        if possible {
            *self = to;
        }
        possible
    }

    pub fn opening(&mut self) -> bool {
        let possible = matches!(self, State::Closed | State::Failed(_));
        if possible {
            *self = State::Loading;
        }
        possible
    }

    pub fn opened(&mut self) -> bool {
        self.step(State::Loading, State::Idle)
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
            State::Closed => false,
            State::Loading | State::Working | State::Waiting => true,
            State::Idle => session_ended,
            State::Failed(Problem::NotReady(_) | Problem::Disconnected(_)) => false,
            State::Failed(_) => matches!(problem, Problem::Disconnected(_)),
        };
        if replaces {
            *self = State::Failed(problem);
        }
    }

    pub fn go_on(&mut self) {
        if matches!(self, State::Failed(_)) {
            *self = State::Idle;
        }
    }

    pub fn close(&mut self) -> bool {
        let possible = *self != State::Closed;
        *self = State::Closed;
        possible
    }

    pub fn retry(&self, session_lives: bool) -> Option<Retry> {
        let State::Failed(problem) = self else {
            return None;
        };
        match problem {
            Problem::Gone(_) => None,
            Problem::NotReady(_) | Problem::Disconnected(_) => Some(Retry::Connect),
            Problem::SignIn(_) | Problem::Folder(_) | Problem::Agent(_) if session_lives => {
                Some(Retry::GoOn)
            }
            Problem::SignIn(_) | Problem::Folder(_) | Problem::Agent(_) => Some(Retry::Open),
        }
    }
}
