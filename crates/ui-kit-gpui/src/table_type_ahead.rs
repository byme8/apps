use std::time::Instant;

use crate::table::TYPE_AHEAD_RESET;

#[derive(Default)]
pub struct TypeAhead {
    prefix: String,
    last: Option<Instant>,
}

impl TypeAhead {
    pub fn find(
        &mut self,
        typed: char,
        now: Instant,
        names: &[Option<&str>],
        current: Option<usize>,
    ) -> Option<usize> {
        if self
            .last
            .is_none_or(|at| now.duration_since(at) >= TYPE_AHEAD_RESET)
        {
            self.prefix.clear();
        }
        self.last = Some(now);
        self.prefix.extend(typed.to_lowercase());
        let first = self.prefix.chars().next()?;
        let repeated = self.prefix.chars().all(|c| c == first);
        let single = first.to_string();
        let (needle, start) = if repeated {
            (single.as_str(), current.map_or(0, |i| i + 1))
        } else {
            (self.prefix.as_str(), current.unwrap_or(0))
        };
        let len = names.len();
        (0..len)
            .map(|n| (start + n) % len)
            .find(|&i| names[i].is_some_and(|name| starts_with_folded(name, needle)))
    }
}

fn starts_with_folded(name: &str, folded_prefix: &str) -> bool {
    let mut name = name.chars().flat_map(char::to_lowercase);
    folded_prefix.chars().all(|c| name.next() == Some(c))
}
