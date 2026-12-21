use super::requests::Request;
use crate::server::command::Answer;
use crate::server::event::Question;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Choice(usize),
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct Picked {
    choices: Vec<usize>,
    other: bool,
    typed: String,
}

impl Picked {
    pub fn has(&self, pick: Pick) -> bool {
        match pick {
            Pick::Choice(at) => self.choices.contains(&at),
            Pick::Other => self.other,
        }
    }

    pub fn typed(&self) -> &str {
        &self.typed
    }

    fn only(&mut self, pick: Pick) {
        self.choices.clear();
        self.other = pick == Pick::Other;
        if let Pick::Choice(at) = pick {
            self.choices.push(at);
        }
    }

    fn toggle(&mut self, pick: Pick) {
        match pick {
            Pick::Other => self.other = !self.other,
            Pick::Choice(at) if self.has(pick) => self.choices.retain(|&chosen| chosen != at),
            Pick::Choice(at) => self.choices.push(at),
        }
    }

    fn answer(&self, question: &Question) -> Option<Answer> {
        let typed = self.typed.trim();
        let missing = if self.other {
            typed.is_empty()
        } else {
            self.choices.is_empty()
        };
        if missing {
            return None;
        }
        let offered = question.choices.iter().enumerate();
        Some(Answer {
            labels: offered
                .filter(|(at, _)| self.choices.contains(at))
                .map(|(_, choice)| choice.label.clone())
                .collect(),
            other: self.other.then(|| typed.to_string()),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Asking {
    pub id: u64,
    pub tool: String,
    pub questions: Vec<Question>,
    picked: Vec<Picked>,
}

impl Request for Asking {
    fn id(&self) -> u64 {
        self.id
    }

    fn tool(&self) -> &str {
        &self.tool
    }
}

impl Asking {
    pub fn new(id: u64, tool: String, questions: Vec<Question>) -> Self {
        let picked = vec![Picked::default(); questions.len()];
        Self {
            id,
            tool,
            questions,
            picked,
        }
    }

    pub fn each(&self) -> impl Iterator<Item = (&Question, &Picked)> {
        self.questions.iter().zip(&self.picked)
    }

    pub fn answers(&self) -> Option<Vec<Answer>> {
        self.each()
            .map(|(question, picked)| picked.answer(question))
            .collect()
    }

    pub fn pick(&mut self, question: usize, pick: Pick) {
        let asked = self.questions.get(question);
        if let (Some(asked), Some(picked)) = (asked, self.picked.get_mut(question)) {
            if asked.multiple {
                picked.toggle(pick);
            } else {
                picked.only(pick);
            }
        }
    }

    pub fn type_other(&mut self, question: usize, typed: &str) {
        let asked = self.questions.get(question);
        if let (Some(asked), Some(picked)) = (asked, self.picked.get_mut(question)) {
            picked.typed = typed.to_string();
            let blank = typed.trim().is_empty();
            if asked.multiple {
                picked.other = !blank;
            } else if !blank {
                picked.only(Pick::Other);
            }
        }
    }
}
