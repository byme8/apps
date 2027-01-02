use crate::desk::Desk;
use crate::desk::agents::{Caller, done, refused};
use crate::desk::board::reports::Placed;
use crate::server::harness_call::{Report, ReportLabel};
use crate::store::standing::{PlacedBy, Placing, Standing};
use crate::thread::ThreadId;
use crate::thread::ending::{Course, cut, cut_at};

const CLOSING: &str = "Harness is closing, so nothing was reported.";
const GONE: &str = "This thread is not in Harness any more, so nothing was reported.";
const NO_TASK: &str =
    "This thread is no task of the main thread of Apparatus, so nothing was reported.";
const BLANK: &str = "The line is empty, so nothing was reported.";
const NO_TURN: &str = "No turn is running in this thread, so nothing was reported.";
const WORKING: &str = "The line is on the board now. The card stays in Working while a command in the background runs; report again when it has ended.";
const SHOWN: &str = "The line is on the board now, and the label counts when this turn ends.";
const LONGEST_PROGRESS: usize = 40;

fn on_one_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

fn standing(label: ReportLabel) -> Standing {
    match label {
        ReportLabel::Ready => Standing::Ready,
        ReportLabel::Decide => Standing::Decide,
        ReportLabel::Check => Standing::Check,
        ReportLabel::Parked => Standing::Parked,
        ReportLabel::Working => Standing::Working,
    }
}

impl Desk {
    fn reportable(&self, thread: ThreadId, report: &Report) -> Result<Placed, &'static str> {
        if self.leaving.is_some() {
            return Err(CLOSING);
        }
        let record = self.store.thread(thread).ok_or(GONE)?;
        if record.task.is_none() {
            return Err(NO_TASK);
        }
        let line = cut(&on_one_line(&report.line));
        if line.is_empty() {
            return Err(BLANK);
        }
        let talk = self.talks.get(&thread);
        if talk.is_none_or(|talk| talk.thread.turned().course != Course::Goes) {
            return Err(NO_TURN);
        }
        let progress = on_one_line(report.progress.as_deref().unwrap_or_default());
        Ok(Placed {
            standing: standing(report.label),
            line,
            placing: Placing {
                progress: cut_at(&progress, LONGEST_PROGRESS),
                is_risky: report.is_risky,
                placed_by: Some(PlacedBy::Agent),
                is_cut_off: false,
            },
        })
    }

    pub(in crate::desk::agents) fn report_called(&mut self, caller: Caller, report: &Report) {
        let placed = match self.reportable(caller.thread, report) {
            Ok(placed) => placed,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        self.write_down(caller.thread, |record| {
            record.line.clone_from(&placed.line);
            record.placing.progress.clone_from(&placed.placing.progress);
            record.placing.is_risky = placed.placing.is_risky;
        });
        let told = if placed.standing == Standing::Working {
            WORKING
        } else {
            SHOWN
        };
        self.reports.give(caller.thread, placed);
        self.answer_call(caller, done(told.to_string()));
    }
}
