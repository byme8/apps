use rust_database::{Result, Snapshot};

use super::entities::StoredUnsent;
use crate::store::conversation::entities::Piece;
use crate::store::conversation::writes::Writes;
use crate::store::conversation::{all, cut, joined, pieces_of};
use crate::thread::unsent::Unsent;

const INLINE: usize = 8 * 1024;
const NO_ENTRY: u64 = 0;

pub fn read(view: &Snapshot, thread: u64, stored: &StoredUnsent) -> Result<Option<Unsent>> {
    let text = match stored {
        StoredUnsent::Nothing => return Ok(Some(Unsent::default())),
        StoredUnsent::Inline(text) => Some(text.clone()),
        StoredUnsent::Pieces { generation } => {
            let rows = all(view, pieces_of(thread, NO_ENTRY))?;
            let pieces = rows.into_iter().map(|row| row.value).collect();
            joined(NO_ENTRY, *generation, pieces).ok()
        }
    };
    Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
}

pub fn put(
    view: &Snapshot,
    writes: &mut Writes,
    thread: u64,
    before: &StoredUnsent,
    unsent: &Unsent,
) -> Result<StoredUnsent> {
    let old = match before {
        StoredUnsent::Pieces { generation } => {
            writes.delete_all(all(view, pieces_of(thread, NO_ENTRY))?);
            Some(*generation)
        }
        StoredUnsent::Nothing | StoredUnsent::Inline(_) => None,
    };
    if unsent.is_empty() {
        return Ok(StoredUnsent::Nothing);
    }
    let text = serde_json::to_string(unsent)?;
    if text.len() <= INLINE {
        return Ok(StoredUnsent::Inline(text));
    }
    let generation = old.map_or(0, |generation| generation + 1);
    for (start, piece) in cut(&text) {
        let piece = Piece {
            thread,
            entry: NO_ENTRY,
            generation,
            start: start as u64,
            text: piece.to_string(),
        };
        writes.create_in(thread, piece);
    }
    Ok(StoredUnsent::Pieces { generation })
}
