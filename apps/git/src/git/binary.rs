use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const GIT_EXE: &str = if cfg!(windows) { "git.exe" } else { "git" };
const KNOWN_DIRS: &[&str] = if cfg!(target_os = "macos") {
    &["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"]
} else {
    &[]
};

const MACHO_64: u32 = 0xfeed_facf;
const FAT: u32 = 0xcafe_babe;
const FAT_64: u32 = 0xcafe_babf;
const FAT_ENTRY: usize = 20;
const FAT_64_ENTRY: usize = 32;
const MAX_FAT_ARCHS: usize = 16;
const CPU_ARM64: u32 = 0x0100_000c;
const CPU_X86_64: u32 = 0x0100_0007;
const NATIVE_CPU: u32 = if cfg!(target_arch = "aarch64") {
    CPU_ARM64
} else {
    CPU_X86_64
};

fn u32_at(bytes: &[u8], at: usize, big_endian: bool) -> Option<u32> {
    let raw: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
    Some(if big_endian {
        u32::from_be_bytes(raw)
    } else {
        u32::from_le_bytes(raw)
    })
}

pub fn macho_runs_here(bytes: &[u8]) -> bool {
    if bytes.starts_with(b"#!") {
        return true;
    }
    match u32_at(bytes, 0, true) {
        Some(FAT) | Some(FAT_64) => {
            let entry = if u32_at(bytes, 0, true) == Some(FAT) {
                FAT_ENTRY
            } else {
                FAT_64_ENTRY
            };
            let count = u32_at(bytes, 4, true).unwrap_or(0) as usize;
            (0..count.min(MAX_FAT_ARCHS))
                .filter_map(|i| u32_at(bytes, 8 + i * entry, true))
                .any(|cpu| cpu == NATIVE_CPU)
        }
        _ => {
            u32_at(bytes, 0, false) == Some(MACHO_64) && u32_at(bytes, 4, false) == Some(NATIVE_CPU)
        }
    }
}

fn runs_here(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    if !cfg!(target_os = "macos") {
        return true;
    }
    let mut head = [0u8; 8 + MAX_FAT_ARCHS * FAT_64_ENTRY];
    let read = std::fs::File::open(path).and_then(|mut f| f.read(&mut head));
    read.is_ok_and(|n| macho_runs_here(&head[..n]))
}

pub fn git_binary() -> &'static Path {
    static GIT: OnceLock<PathBuf> = OnceLock::new();
    GIT.get_or_init(|| {
        let on_path = std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
            .unwrap_or_default();
        on_path
            .into_iter()
            .chain(KNOWN_DIRS.iter().map(PathBuf::from))
            .map(|dir| dir.join(GIT_EXE))
            .find(|p| runs_here(p))
            .unwrap_or_else(|| PathBuf::from(GIT_EXE))
    })
}
