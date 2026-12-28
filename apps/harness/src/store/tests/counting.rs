use std::collections::BTreeMap;
use std::fmt::Debug;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::process;
use crate::store::conversation::{Open, read};
use crate::store::images;
use crate::store::list;
use crate::thread::transcript::kept::Kept;
use crate::thread::transcript::{Content, Entry};

const FOLDER: &str = "HARNESS_COUNT_DIR";
const NEW_FIELDS: &str = "images: [], ";

fn sha256(bytes: &[u8]) -> String {
    let mut child = process::program(Path::new("/usr/bin/shasum"))
        .args(["-a", "256"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("shasum");
    let mut input = child.stdin.take().expect("its input");
    input.write_all(bytes).expect("bytes that are taken");
    drop(input);
    let output = child.wait_with_output().expect("its answer");
    let said = String::from_utf8_lossy(&output.stdout);
    let hash = said.split_whitespace().next().expect("a hash");
    assert_eq!(hash.len(), 64);
    hash.to_string()
}

fn without_new_fields(tool: &str) -> String {
    tool.replace(NEW_FIELDS, "")
}

#[derive(Default)]
struct Count {
    kinds: BTreeMap<String, usize>,
    bytes: usize,
    pictures: usize,
    read: String,
}

impl Count {
    fn take(&mut self, part: &impl Debug) {
        self.read.push_str(&format!("{part:?}\n"));
    }

    fn content(&mut self, content: &Content) {
        let kind = match content {
            Content::Text(text) => {
                self.bytes += text.text.len();
                self.pictures += text.files.len();
                self.take(&(&text.message_id, &text.uuid, text.delivery));
                self.take(&(text.is_steered, &text.files, &text.from, &text.text));
                format!("{:?}", text.speaker)
            }
            Content::Tool(tool) => {
                self.read
                    .push_str(&without_new_fields(&format!("{tool:?}\n")));
                "Tool".to_string()
            }
            Content::Plan(steps) => {
                self.take(steps);
                "Plan".to_string()
            }
            #[allow(unreachable_patterns)]
            _ => "Page".to_string(),
        };
        self.take(&kind);
        *self.kinds.entry(kind).or_default() += 1;
    }

    fn entry(&mut self, entry: &Entry) {
        self.take(&(entry.key, &entry.harness));
        self.content(&entry.content);
    }

    fn beside(&mut self, kept: &Kept) -> String {
        self.take(&(kept.last, &kept.sessions));
        self.take(&kept.topics);
        self.take(&kept.told);
        let mut steps = 0;
        for run in &kept.sub_agents {
            self.take(&(&run.about, &run.harness));
            for content in &run.entries {
                let content = format!("{content:?}").replace("pictures: Unread, ", "");
                self.take(&content);
                steps += 1;
            }
        }
        format!(
            "sessions {} topics {} parts {} sub-agents {} steps {steps}",
            kept.sessions.len(),
            kept.topics.len(),
            kept.told.values().map(Vec::len).sum::<usize>(),
            kept.sub_agents.len()
        )
    }
}

fn thread(kept: &Kept) -> String {
    let mut count = Count::default();
    for entry in &kept.entries {
        count.entry(entry);
    }
    let kinds = format!("{:?}", count.kinds);
    let beside = count.beside(kept);
    format!(
        "entries {} {kinds} bytes {} pictures {} {beside} sha256 {}",
        kept.entries.len(),
        count.bytes,
        count.pictures,
        sha256(count.read.as_bytes())
    )
}

fn pictures(folder: &Path) -> String {
    let files = fs::read_dir(images::folder_in(folder));
    let files = files.into_iter().flatten().flatten();
    let mut files: Vec<PathBuf> = files.map(|file| file.path()).collect();
    files.sort();
    let mut all = Vec::new();
    for file in &files {
        all.extend_from_slice(file.file_name().expect("a name").as_encoded_bytes());
        all.extend(fs::read(file).expect("a picture"));
    }
    format!("picture files {} sha256 {}", files.len(), sha256(&all))
}

pub fn count(folder: &Path) -> Vec<String> {
    let open = Open::at(folder).expect("a database that opens");
    let view = open.view().expect("a view of the database");
    let listed = list::read(&view).expect("a list that can be read");
    let saved = &listed.saved;
    let settled = saved.threads.iter().filter(|thread| thread.settled);
    let mut lines = vec![format!(
        "threads {} settled {} removed {} empty {} unreadable {} groups {} unreadable {}",
        saved.threads.len(),
        settled.count(),
        listed.removed.len(),
        listed.empty.len(),
        listed.unreadable_threads,
        saved.groups.len(),
        listed.unreadable_groups
    )];
    lines.push(format!(
        "list sha256 {}",
        sha256(format!("{saved:?}").as_bytes())
    ));
    let mut ids: Vec<u64> = saved.threads.iter().map(|thread| thread.id.0).collect();
    ids.sort_unstable();
    for id in ids {
        let kept = read(&view, id).expect("a conversation that can be read");
        lines.push(format!("thread {id} {}", thread(&kept)));
    }
    lines.push(pictures(folder));
    lines
}

#[test]
#[ignore = "counts a folder that HARNESS_COUNT_DIR names"]
fn count_a_folder() {
    let folder = std::env::var_os(FOLDER).expect("a folder to count");
    let folder = PathBuf::from(folder);
    assert!(folder.join("harness.db").is_file());
    for line in count(&folder) {
        println!("COUNT {line}");
    }
}
