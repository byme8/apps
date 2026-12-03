use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::cmd::command;
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};

static ENV: Once = Once::new();
static COUNTER: AtomicUsize = AtomicUsize::new(0);

pub struct TestRepo {
    root: PathBuf,
    pub path: PathBuf,
}

fn isolate_env(home: &Path) {
    ENV.call_once(|| {
        let vars = [
            ("GIT_CONFIG_NOSYSTEM", "1".to_string()),
            (
                "GIT_CONFIG_GLOBAL",
                home.join("gitconfig").display().to_string(),
            ),
            ("HOME", home.display().to_string()),
            ("USERPROFILE", home.display().to_string()),
            ("GIT_AUTHOR_NAME", "T".into()),
            ("GIT_AUTHOR_EMAIL", "t@example.com".into()),
            ("GIT_COMMITTER_NAME", "T".into()),
            ("GIT_COMMITTER_EMAIL", "t@example.com".into()),
            ("GIT_CONFIG_COUNT", "1".into()),
            ("GIT_CONFIG_KEY_0", "commit.gpgsign".into()),
            ("GIT_CONFIG_VALUE_0", "false".into()),
        ];
        for (k, v) in vars {
            // SAFETY: the dev tools run tests with --test-threads=1, and every test builds a TestRepo
            // (and so reaches this Once) before it spawns git or another thread.
            unsafe { std::env::set_var(k, v) };
        }
    });
}

impl TestRepo {
    pub fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("nobs_git_test_{}_{n}_{tag}", std::process::id()));
        let path = root.join("repo");
        std::fs::create_dir_all(&path).unwrap();
        isolate_env(&root);
        let repo = Self { root, path };
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    pub fn git(&self, args: &[&str]) -> String {
        let out = command(&self.path).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    pub fn git_stdin(&self, args: &[&str], input: &[u8]) {
        let mut child = command(&self.path)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        assert!(child.wait().unwrap().success());
    }

    pub fn write(&self, rel: &str, content: &str) {
        let file = self.path.join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    pub fn commit_file(&self, rel: &str, content: &str, message: &str) -> String {
        self.write(rel, content);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn checkout_new(&self, branch: &str, from: &str) {
        self.git(&["checkout", "-q", "-b", branch, from]);
    }
}

impl Drop for TestRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
