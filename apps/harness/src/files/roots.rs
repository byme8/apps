use std::path::{Component, Path, PathBuf};

#[derive(Default)]
pub struct Roots(Vec<PathBuf>);

fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            part => plain.push(part),
        }
    }
    plain
}

impl Roots {
    pub fn of(folder: &Path) -> Self {
        let mut roots = Self::default();
        roots.follow(folder);
        roots
    }

    pub fn follow(&mut self, folder: &Path) {
        if self.0.first().is_none_or(|root| root != folder) {
            let roots = std::iter::once(folder.to_path_buf());
            self.0 = roots.chain(folder.canonicalize()).collect();
        }
    }

    pub fn inside<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        let mut inside = self.0.iter();
        let inside = inside.find_map(|root| path.strip_prefix(root).ok());
        inside.filter(|inside| !inside.as_os_str().is_empty())
    }

    pub fn placed(&self, named: &Path) -> PathBuf {
        let Some(folder) = self.0.first() else {
            return plain(named);
        };
        let path = plain(&folder.join(named));
        match self.inside(&path) {
            Some(inside) => folder.join(inside),
            None if self.0.contains(&path) => folder.clone(),
            None => path,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_file_has_one_path() {
        let roots = Roots(vec!["/tmp/work".into(), "/private/tmp/work".into()]);
        for named in [
            "src/list.rs",
            "./src/../src/list.rs",
            "/tmp/work/src/list.rs",
            "/private/tmp/work/src/list.rs",
        ] {
            let placed = roots.placed(Path::new(named));
            assert_eq!(placed, Path::new("/tmp/work/src/list.rs"), "{named}");
        }
        let outside = roots.placed(Path::new("../other/a.txt"));
        assert_eq!(outside, Path::new("/tmp/other/a.txt"));
        let root = roots.placed(Path::new("/private/tmp/work"));
        assert_eq!(root, Path::new("/tmp/work"));
    }
}
