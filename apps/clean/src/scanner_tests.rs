use super::*;

#[test]
fn scans_own_source_dir() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let progress = Arc::new(Progress::default());
    let node = scan(&src, &progress);
    assert!(node.is_dir);
    assert!(node.children.iter().any(|c| c.name == "scanner.rs"));
    let expected: u64 = fs::read_dir(&src)
        .unwrap()
        .map(|e| e.unwrap().metadata().unwrap())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum();
    assert!(node.size >= expected);
    assert_eq!(progress.files.load(Ordering::Relaxed), node.files);
}

#[cfg(unix)]
#[test]
fn deduplicates_hard_links_and_skips_dir_symlinks() {
    let dir = std::env::temp_dir().join(format!("aclean_scan_dedup_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("sub")).unwrap();
    let file = dir.join("sub").join("data.bin");
    fs::write(&file, vec![0xABu8; 64 * 1024]).unwrap();
    fs::hard_link(&file, dir.join("hard.bin")).unwrap();
    std::os::unix::fs::symlink(dir.join("sub"), dir.join("sym_sub")).unwrap();

    let single = fs::metadata(&file).unwrap().blocks() * 512;
    let node = scan(&dir, &Arc::new(Progress::default()));
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(node.size, single);
}

#[cfg(target_os = "macos")]
#[test]
fn skips_macos_data_volume_under_root() {
    let md = fs::symlink_metadata("/").unwrap();
    let progress = Progress::default();
    let ctx = ScanCtx::new(&progress, &md);
    if let Ok(data_md) = fs::symlink_metadata("/System/Volumes/Data") {
        assert!(!ctx.enter_dir(Path::new("/System/Volumes/Data"), &data_md));
    }
    if let Ok(dev_md) = fs::symlink_metadata("/dev") {
        assert!(!ctx.enter_dir(Path::new("/dev"), &dev_md));
    }
}
