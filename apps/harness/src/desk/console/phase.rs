use crate::server::ServerState;
use crate::thread::state::{Problem, State};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    NoThread,
    Starting,
    Closed,
    Opening,
    Refused,
    Live,
    Lost,
}

impl Phase {
    pub fn of(state: &State, has_opened: bool, server: &ServerState) -> Self {
        let phase = match state {
            State::Closed => Self::Closed,
            State::Loading => Self::Opening,
            State::Idle | State::Working | State::Waiting => Self::Live,
            State::Failed(Problem::Disconnected(_)) => Self::Lost,
            State::Failed(_) if has_opened => Self::Live,
            State::Failed(_) => Self::Refused,
        };
        phase.while_starting(server)
    }

    pub fn while_starting(self, server: &ServerState) -> Self {
        match self {
            Self::Closed | Self::Opening if *server == ServerState::Starting => Self::Starting,
            phase => phase,
        }
    }
}
