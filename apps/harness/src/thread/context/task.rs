use crate::thread::message::How;

const ABOUT_TASK: &str = "The user does not write to you there: they follow this thread on a board, and read and answer here. So ask the user here whatever you need to know, and do not send your result to that thread.";
const INVESTIGATE: &str = "Investigate: find out what is asked and propose what to do. Change no file before the user has agreed in this thread.";
const DO: &str = "Do the work that is asked for.";
const ABOUT_REPORT: &str = "Before this turn ends, and each later one, call report with one label and one line of at most 120 characters, because the board shows only these: ready when a plain yes of the user is enough to go on, and the line is the next step; decide when the user has to choose or answer, and the line is the question; check when all is complete and only the user\u{2019}s look is left, and the line is the result; parked when it was put off on purpose or waits for something else; working when something in the background goes on that will wake you.";

pub(super) fn framed(how: How, number: u64, title: &str, text: &str) -> String {
    let wish = match how {
        How::Investigate => INVESTIGATE,
        How::Do => DO,
    };
    format!(
        "<apparatus_task>\nThis is a task from the main agent of thread {number}, \u{201C}{title}\u{201D}, in Harness, which hands out what the user writes to it. {ABOUT_TASK} {wish} {ABOUT_REPORT}\n\n{text}\n</apparatus_task>"
    )
}
