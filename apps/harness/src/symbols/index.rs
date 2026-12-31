use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::SystemTime;

use crate::files::list::{self, SOURCE_MAX, Source};

use super::language::{Language, Parsers};
use super::project::Project;
use super::symbol::Symbol;

const PARSERS_MAX: usize = 8;
const FILES_PER_PARSER: usize = 16;

#[derive(Debug)]
pub struct File {
    pub size: u64,
    pub changed: SystemTime,
    pub source: String,
    pub symbols: Vec<Symbol>,
}

#[derive(Clone, Debug, Default)]
pub struct Files {
    pub found: BTreeMap<String, Arc<File>>,
    pub capped: bool,
}

impl Files {
    pub fn known(&self, project: &Project, inside: &str) -> Option<&Arc<File>> {
        self.found.get(inside).or_else(|| {
            let mut alike = self
                .found
                .iter()
                .filter(|(path, _)| path.eq_ignore_ascii_case(inside));
            let same = alike.find(|(path, _)| project.is_same_file(path, inside));
            same.map(|(_, file)| file)
        })
    }

    pub fn get(&self, project: &Project, inside: &str) -> Result<&File, String> {
        self.known(project, inside).map(Arc::as_ref).ok_or_else(|| {
            let path = project.shown(inside);
            if self.capped {
                return format!(
                    "{path} is not indexed. The project has more files than the index takes, so \
                     some source files are missing."
                );
            }
            format!(
                "{path} is not an indexed file. Indexed are Rust and TypeScript files in UTF-8 up to \
                 {} MB that git does not ignore. Read it with Read and change it with Edit.",
                SOURCE_MAX / (1024 * 1024)
            )
        })
    }

    pub fn refresh(&mut self, project: &Project) -> Result<(), String> {
        let sources = list::sources(&project.root, project.in_git, &super::is_source)?;
        let mut before = std::mem::take(&mut self.found);
        let mut stale = Vec::new();
        for source in sources.files {
            match before.remove(&source.path) {
                Some(file) if file.size == source.size && file.changed == source.changed => {
                    self.found.insert(source.path, file);
                }
                _ => stale.push(source),
            }
        }
        self.capped = sources.capped;
        self.found.extend(parsed(&project.root, &stale)?);
        Ok(())
    }
}

pub fn is_source(path: &str) -> bool {
    Language::of(path).is_some()
}

fn parsed(root: &Path, stale: &[Source]) -> Result<Vec<(String, Arc<File>)>, String> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(stale.len()));
    let work = || -> Result<(), String> {
        let mut parsers = Parsers::default();
        let mut mine = Vec::new();
        while let Some(source) = stale.get(next.fetch_add(1, Ordering::Relaxed)) {
            let Ok(text) = fs::read_to_string(root.join(&source.path)) else {
                continue;
            };
            let file = File {
                size: source.size,
                changed: source.changed,
                symbols: parsers.parse(&source.path, &text)?,
                source: text,
            };
            mine.push((source.path.clone(), Arc::new(file)));
        }
        done.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(mine);
        Ok(())
    };
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let count = stale
        .len()
        .div_ceil(FILES_PER_PARSER)
        .min(cores)
        .min(PARSERS_MAX);
    if count <= 1 {
        if !stale.is_empty() {
            work()?;
        }
    } else {
        thread::scope(|scope| {
            let parsers: Vec<_> = (0..count).map(|_| scope.spawn(work)).collect();
            parsers.into_iter().try_for_each(|parser| {
                parser
                    .join()
                    .unwrap_or_else(|_| Err("A file could not be parsed.".into()))
            })
        })?;
    }
    Ok(done.into_inner().unwrap_or_else(PoisonError::into_inner))
}
