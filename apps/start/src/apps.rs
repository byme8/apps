use std::collections::HashSet;
use std::path::{Path, PathBuf};

use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
    CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, FOLDERID_CommonPrograms, FOLDERID_Programs,
    IEnumShellItems, IShellItem, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderItem,
    SHGetKnownFolderPath, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, ShellLink,
};
use windows::core::{GUID, HSTRING, Interface};

use crate::item::{Item, Target};

#[path = "suite_apps.rs"]
mod suite_apps;

const SKIPPED_NAME: &str = "uninstall";
const SKIPPED_TARGETS: [&str; 6] = [".url", ".txt", ".chm", ".pdf", ".htm", ".html"];
const ENUM_BATCH: usize = 64;
const MAX_PATH_CHARS: usize = 1024;

pub fn scan() -> Vec<Item> {
    // SAFETY: balanced by the CoUninitialize below when it succeeds; the scan runs on this thread.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let items = collect();
    if com.is_ok() {
        // SAFETY: pairs with the successful CoInitializeEx above, after every COM object is dropped.
        unsafe { CoUninitialize() };
    }
    items
}

fn collect() -> Vec<Item> {
    let mut items = suite_apps::scan();
    let mut seen: HashSet<String> = HashSet::new();
    let link = create_link();
    for folder in [FOLDERID_CommonPrograms, FOLDERID_Programs] {
        let Some(root) = known_folder_path(&folder) else {
            continue;
        };
        let mut links = Vec::new();
        walk(&root, &mut links);
        for path in links {
            let Some(name) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
                continue;
            };
            if skipped_name(&name) || link.as_ref().is_some_and(|l| skipped_link(l, &path)) {
                continue;
            }
            let path = path.to_string_lossy().into_owned();
            push_unique(
                &mut items,
                &mut seen,
                Item {
                    name,
                    target: Target::App { path },
                },
            );
        }
    }
    for (name, aumid) in apps_folder() {
        if skipped_name(&name) || skipped_target(&aumid) {
            continue;
        }
        push_unique(
            &mut items,
            &mut seen,
            Item {
                name,
                target: Target::StoreApp { aumid },
            },
        );
    }
    items
}

fn push_unique(items: &mut Vec<Item>, seen: &mut HashSet<String>, item: Item) {
    if seen.insert(item.name.to_lowercase()) {
        items.push(item);
    }
}

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;

fn skipped_name(name: &str) -> bool {
    name.to_lowercase().contains(SKIPPED_NAME)
}

fn skipped_target(target: &str) -> bool {
    let target = target.to_lowercase();
    SKIPPED_TARGETS.iter().any(|ext| target.ends_with(ext))
}

fn known_folder_path(id: &GUID) -> Option<PathBuf> {
    // SAFETY: `id` points to a valid GUID for the duration of the call.
    let raw = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.ok()?;
    // SAFETY: on success `raw` is a NUL-terminated string the shell allocated for this caller.
    let path = unsafe { raw.to_string() }.ok().map(PathBuf::from);
    // SAFETY: `raw` was allocated with CoTaskMemAlloc and is freed once, after the copy above.
    unsafe { CoTaskMemFree(Some(raw.0 as *const _)) };
    path
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(t) if t.is_dir() => walk(&path, out),
            Ok(_)
                if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("lnk")) =>
            {
                out.push(path);
            }
            _ => {}
        }
    }
}

fn create_link() -> Option<IShellLinkW> {
    // SAFETY: COM is initialised on this thread by scan; ShellLink is an in-process class.
    unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.ok()
}

fn skipped_link(link: &IShellLinkW, path: &Path) -> bool {
    let Ok(file) = link.cast::<IPersistFile>() else {
        return false;
    };
    // SAFETY: the HSTRING outlives the call; loading only reads the .lnk file.
    if unsafe { file.Load(&HSTRING::from(path.as_os_str()), STGM_READ) }.is_err() {
        return false;
    }
    let mut buffer = vec![0u16; MAX_PATH_CHARS];
    let mut find = WIN32_FIND_DATAW::default();
    // SAFETY: `buffer` and `find` are writable for their sizes; flag 0 reads the stored path without resolving.
    if unsafe { link.GetPath(&mut buffer, &mut find, 0) }.is_err() {
        return false;
    }
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    skipped_target(&String::from_utf16_lossy(&buffer[..end]))
}

fn apps_folder() -> Vec<(String, String)> {
    let mut out = Vec::new();
    // SAFETY: the GUID is a valid known-folder id; no access token is passed.
    let Ok(folder) = (unsafe {
        SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)
    }) else {
        return out;
    };
    // SAFETY: `folder` is a live shell item and the GUID is a valid handler id.
    let Ok(items) = (unsafe { folder.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) })
    else {
        return out;
    };
    loop {
        let mut batch: Vec<Option<IShellItem>> = vec![None; ENUM_BATCH];
        let mut fetched = 0u32;
        // SAFETY: `batch` has room for its length and `fetched` is a valid out-pointer.
        if unsafe { items.Next(&mut batch, Some(&mut fetched)) }.is_err() || fetched == 0 {
            break;
        }
        for item in batch.into_iter().take(fetched as usize).flatten() {
            if let (Some(name), Some(aumid)) = (
                display_name(&item, SIGDN_NORMALDISPLAY),
                display_name(&item, SIGDN_PARENTRELATIVEPARSING),
            ) {
                out.push((name, aumid));
            }
        }
    }
    out
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    // SAFETY: `item` is a live shell item.
    let raw = unsafe { item.GetDisplayName(kind) }.ok()?;
    // SAFETY: on success `raw` is a NUL-terminated string the shell allocated for this caller.
    let text = unsafe { raw.to_string() }.ok();
    // SAFETY: `raw` was allocated with CoTaskMemAlloc and is freed once, after the copy above.
    unsafe { CoTaskMemFree(Some(raw.0 as *const _)) };
    text.filter(|t| !t.is_empty())
}
