pub fn first(slots: &[Option<&str>]) -> Option<usize> {
    slots.iter().position(Option::is_some)
}

pub fn last(slots: &[Option<&str>]) -> Option<usize> {
    slots.iter().rposition(Option::is_some)
}

pub fn step(slots: &[Option<&str>], current: Option<usize>, forward: bool) -> Option<usize> {
    let len = slots.len();
    let start = match (current, forward) {
        (Some(i), _) => i,
        (None, true) => len.wrapping_sub(1),
        (None, false) => 0,
    };
    (1..=len)
        .map(|n| {
            if forward {
                start.wrapping_add(n) % len
            } else {
                (start + len - n % len) % len
            }
        })
        .find(|&i| slots[i].is_some())
}

pub fn type_ahead(slots: &[Option<&str>], current: Option<usize>, ch: char) -> Option<usize> {
    let len = slots.len();
    let from = current.map_or(0, |i| i + 1);
    let wanted = ch.to_lowercase().next()?;
    (0..len).map(|n| (from + n) % len).find(|&i| {
        slots[i].is_some_and(|label| {
            label.chars().next().and_then(|c| c.to_lowercase().next()) == Some(wanted)
        })
    })
}
