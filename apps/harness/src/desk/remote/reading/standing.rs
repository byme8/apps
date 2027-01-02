use harness_remote::wire;

use crate::desk::talk::Talk;
use crate::link::standing::{Ask, Phase, Piece, Question, Request, Trouble};

fn phase(phase: Phase) -> wire::Phase {
    match phase {
        Phase::Loading => wire::Phase::Loading,
        Phase::Ready => wire::Phase::Ready,
        Phase::Working => wire::Phase::Working,
        Phase::Stopped => wire::Phase::Stopped,
    }
}

fn lines(parts: impl IntoIterator<Item = String>) -> String {
    let parts = parts.into_iter().filter(|part| !part.trim().is_empty());
    parts.collect::<Vec<_>>().join("\n")
}

fn words(pieces: &[Piece]) -> String {
    pieces.iter().map(|piece| piece.text.as_str()).collect()
}

fn trouble(trouble: &Trouble) -> String {
    lines([words(&trouble.title), words(&trouble.detail)])
}

fn question(question: &Question) -> String {
    let options = question.options.iter().map(|option| {
        let about = &option.description;
        let between = if about.is_empty() { "" } else { ": " };
        format!("- {}{between}{about}", option.label)
    });
    lines([question.text.clone()].into_iter().chain(options))
}

fn asked_for(talk: &Talk, request: &Request) -> String {
    let body = request.entry.zip(talk.view(None));
    let body = body.and_then(|(entry, view)| view.bodies.get(&entry));
    let command = body.and_then(|body| body.command.clone());
    let paths = body.into_iter().flat_map(|body| body.paths.clone());
    lines(
        [request.title.clone()]
            .into_iter()
            .chain(command)
            .chain(paths),
    )
}

fn asked(talk: &Talk, opening: u64, request: &Request) -> wire::Asked {
    let (title, text) = match &request.ask {
        Ask::Permission { question, .. } => (question.clone(), asked_for(talk, request)),
        Ask::Questions { questions, .. } => {
            let title = match questions.as_slice() {
                [one] if !one.header.is_empty() => one.header.clone(),
                [_] => "A question".to_string(),
                many => format!("{} questions", many.len()),
            };
            let texts: Vec<String> = questions.iter().map(question).collect();
            (title, texts.join("\n\n"))
        }
    };
    wire::Asked {
        opening,
        number: request.id,
        entry: request.entry,
        title,
        text,
    }
}

pub fn of(talk: &Talk) -> wire::Standing {
    let standing = talk.standing();
    let requests = talk.opening().into_iter().flat_map(|opening| {
        let requests = standing.requests.iter();
        requests.map(move |request| asked(talk, opening, request))
    });
    wire::Standing {
        phase: phase(standing.phase),
        in_turn: standing.in_turn,
        status: standing.status.clone(),
        activity: standing.preparing.clone().or(standing.activity.clone()),
        trouble: standing.trouble.as_ref().map(trouble),
        requests: requests.collect(),
    }
}
