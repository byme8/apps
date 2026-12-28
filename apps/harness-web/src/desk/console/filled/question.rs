use crate::link::beside::console::AskedQuestion;
use crate::server::event::{Question, QuestionChoice};
use crate::server::manual::Act;

fn choice(label: &str) -> QuestionChoice {
    QuestionChoice {
        label: label.to_string(),
        description: String::new(),
        preview: None,
    }
}

fn question(asked: &AskedQuestion) -> Result<Question, String> {
    let text = asked.text.trim();
    if text.is_empty() {
        return Err("Write the question first.".to_string());
    }
    let labels = asked.choices.lines().map(str::trim);
    let choices: Vec<_> = labels.filter(|l| !l.is_empty()).map(choice).collect();
    if choices.is_empty() {
        return Err("Write at least one choice first.".to_string());
    }
    Ok(Question {
        header: asked.header.trim().to_string(),
        text: text.to_string(),
        multiple: asked.is_multiple,
        choices,
    })
}

pub fn act(asked: &[AskedQuestion]) -> Result<Act, String> {
    if asked.is_empty() {
        return Err("Write the question first.".to_string());
    }
    let questions: Result<Vec<_>, _> = asked.iter().map(question).collect();
    questions.map(|questions| Act::Question { questions })
}
