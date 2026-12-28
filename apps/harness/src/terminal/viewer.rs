use std::time::{Duration, Instant};

use super::SendBytes;

const MOST_UNTAKEN: usize = 256 * 1024;
const GOES_ON_AT: usize = 64 * 1024;
const LARGEST_PIECE: usize = 32 * 1024;
const BETWEEN_PIECES: Duration = Duration::from_millis(8);
const LONGEST_SILENCE: Duration = Duration::from_secs(1);

const WHOLE: u8 = 1;
const MORE: u8 = 2;

pub struct Viewer {
    send: SendBytes,
    view: u32,
    untaken: usize,
    waiting: Vec<u8>,
    sent: Option<Instant>,
    silent_since: Option<Instant>,
    is_lost: bool,
    is_gone: bool,
}

impl Viewer {
    pub fn new(send: SendBytes) -> Self {
        Self {
            send,
            view: 0,
            untaken: 0,
            waiting: Vec::new(),
            sent: None,
            silent_since: None,
            is_lost: false,
            is_gone: false,
        }
    }

    pub fn is_gone(&self) -> bool {
        self.is_gone
    }

    pub fn takes_more(&self) -> bool {
        self.silent_since.is_none()
    }

    pub fn show_whole(&mut self, view: u32, content: &[u8], now: Instant) {
        self.view = view;
        self.is_lost = false;
        self.untaken = 0;
        self.silent_since = None;
        self.waiting.clear();
        self.send(WHOLE, content, now);
    }

    pub fn add(&mut self, bytes: &[u8], now: Instant) {
        if self.is_lost {
            return;
        }
        self.waiting.extend(bytes);
        self.tick(now);
    }

    pub fn taken(&mut self, view: u32, bytes: usize, now: Instant) -> bool {
        if view != self.view {
            return false;
        }
        self.untaken = self.untaken.saturating_sub(bytes);
        if self.untaken <= GOES_ON_AT {
            self.silent_since = None;
        } else if self.silent_since.is_some() {
            self.silent_since = Some(now);
        }
        self.is_lost
    }

    pub fn tick(&mut self, now: Instant) {
        if self
            .silent_since
            .is_some_and(|since| now >= since + LONGEST_SILENCE)
        {
            self.is_lost = true;
            self.untaken = 0;
            self.silent_since = None;
            self.waiting.clear();
        }
        let is_large = self.waiting.len() >= LARGEST_PIECE;
        let is_due = self.piece_due().is_some_and(|due| now >= due);
        if is_large || is_due {
            let piece = std::mem::take(&mut self.waiting);
            self.send(MORE, &piece, now);
        }
    }

    pub fn due(&self) -> Option<Instant> {
        let lost = self.silent_since.map(|since| since + LONGEST_SILENCE);
        [lost, self.piece_due()].into_iter().flatten().min()
    }

    fn piece_due(&self) -> Option<Instant> {
        let sent = self.sent.map(|sent| sent + BETWEEN_PIECES);
        (!self.waiting.is_empty()).then(|| sent.unwrap_or_else(Instant::now))
    }

    fn send(&mut self, kind: u8, bytes: &[u8], now: Instant) {
        let view = self.view.to_le_bytes();
        let frame = [&[kind], &view[..], bytes].concat();
        self.is_gone |= !(self.send)(frame);
        self.sent = Some(now);
        self.untaken += bytes.len();
        if self.untaken >= MOST_UNTAKEN && self.silent_since.is_none() {
            self.silent_since = Some(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use flume::Receiver;

    use super::*;

    const KB: usize = 1024;

    fn viewer(at: Instant) -> (Viewer, Receiver<Vec<u8>>) {
        let (pieces, sent) = flume::unbounded();
        let mut viewer = Viewer::new(Box::new(move |piece| pieces.send(piece).is_ok()));
        viewer.show_whole(1, b"", at);
        assert_eq!(sent.recv(), Ok(vec![WHOLE, 1, 0, 0, 0]));
        (viewer, sent)
    }

    fn fill(viewer: &mut Viewer, now: Instant) -> usize {
        let mut given = 0;
        while viewer.takes_more() {
            viewer.add(&[b'y'; 32 * KB], now);
            given += 32 * KB;
        }
        given
    }

    #[test]
    fn a_letter_after_a_pause_goes_at_once_and_the_next_waits() {
        let start = Instant::now();
        let (mut viewer, sent) = viewer(start);
        let later = start + BETWEEN_PIECES;

        viewer.add(b"a", later);
        assert_eq!(sent.try_recv(), Ok(vec![MORE, 1, 0, 0, 0, b'a']));
        viewer.add(b"b", later);
        viewer.add(b"c", later);
        assert!(sent.try_recv().is_err());
        assert_eq!(viewer.due(), Some(later + BETWEEN_PIECES));
        viewer.tick(later + BETWEEN_PIECES);
        assert_eq!(sent.try_recv(), Ok(vec![MORE, 1, 0, 0, 0, b'b', b'c']));
        assert_eq!(viewer.due(), None);
    }

    #[test]
    fn the_shell_waits_at_256_kb_and_goes_on_at_64() {
        let now = Instant::now();
        let (mut viewer, _sent) = viewer(now);
        assert_eq!(fill(&mut viewer, now), 256 * KB);

        assert!(!viewer.taken(1, 160 * KB, now));
        assert!(!viewer.takes_more());
        assert!(!viewer.taken(1, 32 * KB, now));
        assert!(viewer.takes_more());
    }

    #[test]
    fn a_whole_content_counts_and_what_was_taken_of_an_older_one_does_not() {
        let now = Instant::now();
        let (mut viewer, _sent) = viewer(now);
        viewer.show_whole(2, &vec![b'x'; 900 * KB], now);
        assert!(!viewer.takes_more());
        viewer.taken(1, 900 * KB, now);
        assert!(!viewer.takes_more());
        viewer.taken(2, 900 * KB, now);
        assert!(viewer.takes_more());
    }

    #[test]
    fn a_window_that_is_silent_for_a_second_holds_nothing_up_and_starts_anew() {
        let start = Instant::now();
        let (mut viewer, sent) = viewer(start);
        fill(&mut viewer, start);
        let alive = start + LONGEST_SILENCE / 2;
        viewer.taken(1, 32 * KB, alive);
        viewer.tick(start + LONGEST_SILENCE);
        assert!(!viewer.takes_more());

        assert_eq!(viewer.due(), Some(alive + LONGEST_SILENCE));
        viewer.tick(alive + LONGEST_SILENCE);
        assert!(viewer.takes_more());
        sent.try_iter().count();
        viewer.add(&[b'y'; 64 * KB], alive + LONGEST_SILENCE);
        assert!(sent.try_recv().is_err());
        assert_eq!(viewer.due(), None);

        assert!(viewer.taken(1, 32 * KB, alive + LONGEST_SILENCE));
    }

    #[test]
    fn a_window_that_is_gone_is_told() {
        let now = Instant::now();
        let (mut viewer, sent) = viewer(now);
        drop(sent);
        viewer.add(&[b'y'; 32 * KB], now);
        assert!(viewer.is_gone());
    }
}
