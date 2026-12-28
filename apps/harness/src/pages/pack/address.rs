use std::path::{Component, Path, PathBuf};

use percent_encoding::{
    AsciiSet, CONTROLS, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode,
};

const IN_A_PATH: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');
const IN_THE_REST: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'\'')
    .add(b'(')
    .add(b')')
    .add(b'<')
    .add(b'>')
    .add(b'\\');

pub fn of(prefix: &str, roots: &[PathBuf], path: &Path) -> Option<String> {
    let mut inside = roots.iter().enumerate();
    let (at, inside) =
        inside.find_map(|(at, root)| Some((at, path.strip_prefix(root).ok()?.to_str()?)))?;
    let parts = inside.split('/');
    let parts = parts.map(|part| utf8_percent_encode(part, IN_A_PATH).to_string());
    Some(format!(
        "{prefix}{at}/{}",
        parts.collect::<Vec<_>>().join("/")
    ))
}

pub fn rest_of(named: &str) -> String {
    let start = named.trim().find(['?', '#']);
    let rest = start.map_or("", |start| &named.trim()[start..]);
    utf8_percent_encode(rest, IN_THE_REST).to_string()
}

pub fn read(asked: &str, roots: &[PathBuf]) -> Option<(usize, PathBuf)> {
    let (at, path) = asked.split_once('/')?;
    let at: usize = at.parse().ok()?;
    let mut inside = PathBuf::new();
    for part in path.split('/') {
        let part = percent_decode_str(part).decode_utf8().ok()?;
        let is_plain = !part.contains(['/', '\0']) && !part.starts_with('.');
        let mut parts = Path::new(part.as_ref()).components();
        match (parts.next(), parts.next()) {
            (Some(Component::Normal(name)), None) if is_plain => inside.push(name),
            _ => return None,
        }
    }
    Some((at, roots.get(at)?.join(inside)))
}
