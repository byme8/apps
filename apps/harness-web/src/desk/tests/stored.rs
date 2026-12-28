use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use super::LONGEST_WAIT;
use crate::store::Store;
use crate::store::conversation::FILE;
use crate::store::record::Saved;
use crate::store::tests::support::Scratch;

type Written = Arc<OnceLock<Vec<u8>>>;

fn written(empty: Option<&[u8]>, saved: Option<Saved>) -> Vec<u8> {
    let made = Scratch::new();
    if let Some(empty) = empty {
        fs::write(made.file(FILE), empty).expect("an empty store");
    }
    let mut store = Store::open(made.path().to_path_buf(), None);
    assert!(store.wait_for_list(LONGEST_WAIT));
    if let Some(saved) = saved {
        store.put(saved);
    }
    assert!(store.end());
    drop(store);
    fs::read(made.file(FILE)).expect("a store that was written")
}

fn stored(saved: Saved) -> Written {
    static EMPTY: OnceLock<Vec<u8>> = OnceLock::new();
    static STORES: OnceLock<Mutex<HashMap<String, Written>>> = OnceLock::new();
    let stores = STORES.get_or_init(Mutex::default);
    let store = {
        let mut stores = stores.lock().expect("no panic before");
        stores.entry(format!("{saved:?}")).or_default().clone()
    };
    store.get_or_init(|| {
        let empty = EMPTY.get_or_init(|| written(None, None));
        written(Some(empty), Some(saved))
    });
    store
}

pub fn put(folder: &Path, saved: Saved) {
    let store = stored(saved);
    let bytes = store.get().expect("a store that was just written");
    fs::create_dir_all(folder).expect("the data folder");
    fs::write(folder.join(FILE), bytes).expect("a store of the test's own");
}
