use std::path::{Path, PathBuf};
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::git::cmd::command;

fn root() -> PathBuf {
    let temp = std::env::temp_dir();
    #[cfg(not(windows))]
    let temp = temp.canonicalize().unwrap_or(temp);
    temp.join("a-git-e2e")
}

pub fn isolate_git() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::fs::create_dir_all(root()).unwrap();
        let config = root().join(format!("{}.gitconfig", std::process::id()));
        std::fs::write(&config, "").unwrap();
        // SAFETY: every e2e test calls this before it touches gpui or spawns git, and `call_once`
        // blocks the other callers until the variables are set, so nothing reads the environment
        // concurrently.
        unsafe {
            std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
            std::env::set_var("GIT_CONFIG_GLOBAL", &config);
            for (key, value) in [("NAME", "Test Author"), ("EMAIL", "author@example.invalid")] {
                std::env::set_var(format!("GIT_AUTHOR_{key}"), value);
                std::env::set_var(format!("GIT_COMMITTER_{key}"), value);
            }
        }
    });
}

pub struct Repo(PathBuf);

impl Repo {
    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn git(&self, args: &[&str]) -> String {
        let out = command(&self.0).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "git {args:?} failed with {}: {} {}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim_end().to_string()
    }

    pub fn git_any(&self, args: &[&str]) -> String {
        let out = command(&self.0).args(args).output().unwrap();
        String::from_utf8_lossy(&out.stdout).trim_end().to_string()
    }

    pub fn count(&self, args: &[&str]) -> usize {
        let mut full = vec!["rev-list", "--count"];
        full.extend_from_slice(args);
        self.git(&full).parse().unwrap()
    }

    pub fn subjects(&self, args: &[&str]) -> Vec<String> {
        let mut full = vec!["log", "--format=%s"];
        full.extend_from_slice(args);
        self.git(&full).lines().map(str::to_string).collect()
    }

    pub fn marks(&self, a: &str, b: &str) -> (usize, usize, usize) {
        let range = format!("{a}...{b}");
        let out = self.git(&["rev-list", "--left-right", "--cherry-mark", &range]);
        let n = |c: char| out.lines().filter(|l| l.starts_with(c)).count();
        (n('<'), n('>'), n('='))
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn commit(&self, subject: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
    }

    pub fn new(test: &str) -> Repo {
        isolate_git();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = root().join(format!("{}-{test}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        let repo = Repo(path);
        repo.git(&["init", "-q", "-b", "main"]);
        repo.write("greeting.txt", "hello\n");
        repo.write("config.json", "{\"mode\": \"base\"}\n");
        repo.write("README.md", "Readme with a tpyo\n");
        repo.write("old.txt", "to be removed\n");
        repo.write("src/lib.txt", "library\n");
        repo.commit("Initial commit");

        repo.git(&["switch", "-q", "-c", "feature/greetings"]);
        repo.write("greeting.txt", "hello from the feature\n");
        repo.write("config.json", "{\"mode\": \"feature\"}\n");
        repo.commit("Greet from the feature");
        repo.write("README.md", "Readme with a typo\n");
        repo.commit("Fix typo in README");
        let picked = repo.git(&["rev-parse", "HEAD"]);
        repo.write("docs/new_feature.txt", "new\n");
        repo.git(&["rm", "-q", "old.txt"]);
        repo.commit("Add new feature and drop old file");

        repo.git(&["switch", "-q", "main"]);
        repo.write("greeting.txt", "hello from main\n");
        repo.write("config.json", "{\"mode\": \"main\"}\n");
        repo.commit("Greet from main");
        repo.write("main_only.txt", "main\n");
        repo.commit("Add a main-only file");
        repo.git(&["cherry-pick", &picked]);
        repo.git(&["branch", "release"]);
        repo.git(&["tag", "v1.1.0"]);
        repo.write("later.txt", "later\n");
        repo.commit("Work after the release");
        repo
    }
}

impl Repo {
    pub fn empty(test: &str) -> Repo {
        isolate_git();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = root().join(format!("{}-{test}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Repo(path)
    }

    pub fn bare(test: &str) -> Repo {
        let repo = Repo::empty(test);
        repo.git(&["init", "-q", "--bare", "-b", "main"]);
        repo
    }

    pub fn cloned(origin: &Repo, test: &str) -> Repo {
        let repo = Repo::empty(test);
        let from = origin.path().to_str().unwrap().to_string();
        repo.git(&["clone", "-q", &from, "."]);
        repo
    }

    pub fn remote_pair(test: &str) -> (Repo, Repo, Repo) {
        let bare = Repo::bare(&format!("{test}-origin"));
        let seed = Repo::empty(&format!("{test}-seed"));
        seed.git(&["init", "-q", "-b", "main"]);
        seed.write(
            "base.txt", "base
",
        );
        seed.commit("Base commit");
        let url = bare.path().to_str().unwrap().to_string();
        seed.git(&["remote", "add", "origin", &url]);
        seed.git(&["push", "-q", "-u", "origin", "main"]);
        let local = Repo::cloned(&bare, &format!("{test}-local"));
        (bare, seed, local)
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
