use super::phase::Phase;
use super::played::Played;
use crate::link::beside::console::Whys;
use crate::server::ServerState;

pub type Why = Option<&'static str>;

#[derive(Clone, Copy, Debug)]
pub enum Gate {
    Act,
    Play,
    End,
    TakeBack,
}

pub struct Stand<'a> {
    pub phase: Phase,
    pub played: &'a Played,
    pub server: &'a ServerState,
    pub takes_message: bool,
}

impl Stand<'_> {
    pub fn why(&self, gate: Gate) -> Why {
        match gate {
            Gate::Act => self.why_not_act(),
            Gate::Play => self.why_not_play(),
            Gate::End => self.why_not_end(),
            Gate::TakeBack => self.why_blocked(),
        }
    }

    pub fn why_blocked(&self) -> Why {
        match self.phase {
            Phase::NoThread => Some("Open a thread in Harness first"),
            Phase::Starting => Some("Harness is still starting"),
            Phase::Opening => Some("Harness is still opening the thread"),
            Phase::Refused => Some("The session did not start. Harness says why"),
            Phase::Lost => Some("The server has exited. Press Retry in Harness"),
            Phase::Live if !self.played.state.living => {
                Some("The session has crashed. Press Retry in Harness")
            }
            Phase::Closed | Phase::Live => None,
        }
    }

    pub fn why_not_act(&self) -> Why {
        let playing = self.played.state.scenario.is_some();
        self.why_blocked()
            .or_else(|| playing.then_some("A scenario is playing. Press Stop playing first"))
    }

    fn why_not_play(&self) -> Why {
        let retry = !self.played.state.in_turn && !self.takes_message;
        self.why_not_act()
            .or_else(|| retry.then_some("Press Retry in Harness first"))
    }

    fn why_not_end(&self) -> Why {
        let idle = !self.played.state.in_turn;
        self.why_not_act()
            .or_else(|| idle.then_some("Send a message in Harness first"))
    }

    fn why_not_save(&self) -> Why {
        (!self.played.state.can_save).then_some("Nothing was done by hand since the last message")
    }

    pub fn whys(&self) -> Whys {
        let said = |why: Why| why.map(str::to_string);
        Whys {
            act: said(self.why_not_act()),
            play: said(self.why_not_play()),
            end: said(self.why_not_end()),
            take_back: said(self.why_blocked()),
            save: said(self.why_not_save()),
        }
    }
}
