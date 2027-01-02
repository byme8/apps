use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use flume::Sender;

use super::name_of;
use crate::desk::{Note, aside};
use crate::files::read::{Text, Unread, read};
use crate::pages::open::Reading;
use crate::pages::open::eyes::{Eyes, Source};
use crate::pages::open::follow::{Found, Missed};
use crate::thread::ThreadId;

const LONGEST_UNREST: Duration = Duration::from_millis(600);

pub struct Heard {
    pub thread: ThreadId,
    pub round: u32,
    pub found: Told,
}

pub enum Told {
    Text(Found<Text>),
    Page(Found<Reading>),
}

pub struct Following {
    pub round: u32,
    stop: Arc<AtomicBool>,
}

impl Drop for Following {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

struct TextFile(PathBuf);

impl Source for TextFile {
    type Read = Text;
    const LONGEST_UNREST: Option<Duration> = Some(LONGEST_UNREST);

    fn path(&self) -> PathBuf {
        self.0.clone()
    }

    fn read(&self, _: &AtomicBool) -> Result<Text, Missed> {
        read(&self.0).map_err(|why| match why {
            Unread::Missing => Missed::Gone,
            why => Missed::Refused(why.said(&name_of(&self.0))),
        })
    }

    fn beside(_: &Text) -> BTreeSet<PathBuf> {
        BTreeSet::new()
    }
}

impl Following {
    pub fn start(path: &Path, (thread, round): (ThreadId, u32), inbox: Sender<Note>) -> Self {
        let stop = Arc::<AtomicBool>::default();
        let tell = move |found| {
            let _ = inbox.send(Note::SidePanel(Heard {
                thread,
                round,
                found: Told::Text(found),
            }));
        };
        let eyes = Eyes::new(TextFile(path.to_path_buf()), stop.clone(), tell);
        aside("harness-panel", move || eyes.follow());
        Self { round, stop }
    }
}
