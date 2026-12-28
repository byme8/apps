use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use tauri::{AppHandle, DragDropEvent, Manager, PhysicalPosition};

use super::Desk;
use crate::desk::{Moved, Note, WindowName};

const FRAME: Duration = Duration::from_millis(16);

static DRAG: Mutex<Drags> = Mutex::new(Drags { last: None });

struct Drags {
    last: Option<(Instant, (i32, i32))>,
}

fn point(position: PhysicalPosition<f64>) -> (i32, i32) {
    let PhysicalPosition { x, y } = position.cast::<i32>();
    (x, y)
}

impl Drags {
    fn moved(&mut self, event: &DragDropEvent, now: Instant) -> Option<Moved> {
        match event {
            DragDropEvent::Enter { paths, position } => {
                let (x, y) = point(*position);
                self.last = (!paths.is_empty()).then_some((now, (x, y)));
                self.last?;
                let files = Some(paths.clone());
                Some(Moved::Over { files, x, y })
            }
            DragDropEvent::Over { position } => {
                let (x, y) = point(*position);
                let (seen, at) = self.last?;
                if at == (x, y) || now.duration_since(seen) < FRAME {
                    return None;
                }
                self.last = Some((now, (x, y)));
                let files = None;
                Some(Moved::Over { files, x, y })
            }
            DragDropEvent::Drop { paths, position } => {
                self.last.take()?;
                let (x, y) = point(*position);
                let files = paths.clone();
                Some(Moved::Dropped { files, x, y })
            }
            DragDropEvent::Leave => self.last.take().map(|_| Moved::Left),
            _ => None,
        }
    }
}

pub fn dragged(app: &AppHandle, window: WindowName, event: &DragDropEvent) {
    let mut drag = DRAG.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(moved) = drag.moved(event, Instant::now())
        && let Some(desk) = app.try_state::<Desk>()
    {
        let _ = desk.send(Note::Dragged { window, moved });
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn at(x: i32, y: i32) -> PhysicalPosition<f64> {
        PhysicalPosition::new(x.into(), y.into())
    }

    fn enters(paths: Vec<PathBuf>) -> DragDropEvent {
        let position = at(1, 2);
        DragDropEvent::Enter { paths, position }
    }

    fn over(x: i32) -> DragDropEvent {
        let position = at(x, 2);
        DragDropEvent::Over { position }
    }

    #[test]
    fn a_drag_tells_its_files_once_and_its_place_once_for_each_frame() {
        let files = vec![PathBuf::from("/tmp/a b.png")];
        let mut drags = Drags { last: None };
        let start = Instant::now();
        let entered = drags.moved(&enters(files.clone()), start);
        let (x, y) = (1, 2);
        let first = Some(files.clone());
        assert_eq!(entered, Some(Moved::Over { files: first, x, y }));

        assert_eq!(drags.moved(&over(5), start + FRAME / 2), None);
        let later = Some(Moved::Over {
            files: None,
            x: 5,
            y,
        });
        assert_eq!(drags.moved(&over(5), start + FRAME), later);
        assert_eq!(drags.moved(&over(5), start + FRAME * 3), None, "it rests");

        let (paths, position) = (files.clone(), at(6, 2));
        let dropped = drags.moved(&DragDropEvent::Drop { paths, position }, start);
        assert_eq!(dropped, Some(Moved::Dropped { files, x: 6, y }));
        assert_eq!(drags.moved(&DragDropEvent::Leave, start), None);
    }

    #[test]
    fn a_drag_without_files_is_not_told() {
        let mut drags = Drags { last: None };
        let start = Instant::now();
        assert_eq!(drags.moved(&enters(Vec::new()), start), None);
        assert_eq!(drags.moved(&over(5), start + FRAME), None);
        let (paths, position) = (Vec::new(), at(5, 2));
        let dropped = DragDropEvent::Drop { paths, position };
        assert_eq!(drags.moved(&dropped, start), None);
        assert_eq!(drags.moved(&DragDropEvent::Leave, start), None);
    }

    #[test]
    fn a_drag_that_leaves_says_so() {
        let mut drags = Drags { last: None };
        let start = Instant::now();
        drags.moved(&enters(vec![PathBuf::from("/tmp/a")]), start);
        assert_eq!(drags.moved(&DragDropEvent::Leave, start), Some(Moved::Left));
    }
}
