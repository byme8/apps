use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::term::{Config, TermMode};
use alacritty_terminal::vte::ansi::{Processor, StdSyncHandler};

use super::pty::Size;
use super::snapshot;
use super::tail::Tail;

const SCROLLBACK: usize = 10_000;

#[derive(Clone, Default)]
struct Listener(Rc<RefCell<Vec<Event>>>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        self.0.borrow_mut().push(event);
    }
}

pub enum Said {
    Answer(String),
    Copy(String),
}

pub struct Screen {
    size: Size,
    term: Term<Listener>,
    parser: Processor<StdSyncHandler>,
    tail: Tail,
    heard: Listener,
}

impl Screen {
    pub fn new(size: Size) -> Self {
        let config = Config {
            scrolling_history: SCROLLBACK,
            ..Config::default()
        };
        let heard = Listener::default();
        Self {
            size,
            term: Term::new(config, &size, heard.clone()),
            parser: Processor::new(),
            tail: Tail::default(),
            heard,
        }
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn resize(&mut self, size: Size) {
        self.size = size;
        self.term.resize(size);
    }

    pub fn follow(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.term, bytes);
        self.tail.follow(bytes);
    }

    pub fn held_until(&self) -> Option<Instant> {
        self.parser.sync_timeout().sync_timeout()
    }

    pub fn show_held(&mut self) {
        self.parser.stop_sync(&mut self.term);
    }

    pub fn is_full_screen(&self) -> bool {
        self.term.mode().contains(TermMode::ALT_SCREEN)
    }

    pub fn whole(&mut self) -> Vec<u8> {
        self.show_held();
        let mut content = snapshot::of(&mut self.term);
        content.extend(self.tail.begun());
        content
    }

    pub fn said(&mut self) -> Vec<Said> {
        let window = self.size.window();
        let heard = self.heard.0.take().into_iter();
        let said = heard.filter_map(|event| match event {
            Event::PtyWrite(text) => Some(Said::Answer(text)),
            Event::TextAreaSizeRequest(says) => Some(Said::Answer(says(window))),
            Event::ClipboardStore(_, text) => Some(Said::Copy(text)),
            _ => None,
        });
        said.collect()
    }
}
