use std::path::PathBuf;

use serde::Deserialize;

use crate::desk::{Moved, Note, WindowName};

const AWAY: &str = "drag-away";

#[derive(Deserialize)]
struct Over {
    x: i32,
    y: i32,
    files: Option<Vec<PathBuf>>,
}

#[derive(Deserialize)]
struct Dropped {
    x: i32,
    y: i32,
    files: Vec<PathBuf>,
}

fn moved(line: &str) -> Option<Moved> {
    if line == AWAY {
        return Some(Moved::Left);
    }
    match line.split_once(' ')? {
        ("drag", place) => {
            let Over { x, y, files } = serde_json::from_str(place).ok()?;
            Some(Moved::Over { files, x, y })
        }
        ("drop", place) => {
            let Dropped { x, y, files } = serde_json::from_str(place).ok()?;
            Some(Moved::Dropped { files, x, y })
        }
        _ => None,
    }
}

pub fn note_of(line: &str) -> Option<Note> {
    let window = WindowName::Main;
    moved(line).map(|moved| Note::Dragged { window, moved })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_tells_where_files_are_dragged() {
        let (x, y) = (3, 4);
        let some = || vec![PathBuf::from("/tmp/a b.txt")];
        let files = Some(some());
        let with_files = r#"drag {"x":3,"y":4,"files":["/tmp/a b.txt"]}"#;
        assert_eq!(moved(with_files), Some(Moved::Over { files, x, y }));
        let files = None;
        let on = r#"drag {"x":3,"y":4}"#;
        assert_eq!(moved(on), Some(Moved::Over { files, x, y }));
        let files = some();
        let dropped = r#"drop {"x":3,"y":4,"files":["/tmp/a b.txt"]}"#;
        assert_eq!(moved(dropped), Some(Moved::Dropped { files, x, y }));
        assert_eq!(moved("drag-away"), Some(Moved::Left));
        for odd in [
            "drag",
            r#"drop {"x":3,"y":4}"#,
            "drag-away now",
            "dragged {}",
            "",
        ] {
            assert_eq!(moved(odd), None, "{odd}");
        }
    }
}
