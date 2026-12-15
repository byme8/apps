use std::path::Path;

use super::ServerKind;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope(pub Option<String>);

impl Scope {
    pub fn covers(&self, kind: ServerKind, root: &Path, path: &Path) -> bool {
        let (ServerKind::TypeScript, Some(folder)) = (kind, &self.0) else {
            return true;
        };
        path.strip_prefix(root)
            .is_ok_and(|rel| rel.starts_with(folder))
    }
}
