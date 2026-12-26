use std::collections::HashMap;

use super::super::Spot;
use super::super::model::SectionKey;
use crate::thread::ThreadId;

#[derive(Clone, Copy)]
pub struct Kept {
    pub before: usize,
    pub after: usize,
}

type Home<'a> = (Option<&'a SectionKey>, usize);

fn threads_of(spots: &[Option<Spot>]) -> Vec<(ThreadId, Home<'_>)> {
    let mut section = None;
    let mut threads = Vec::new();
    for (at, spot) in spots.iter().enumerate() {
        match spot {
            Some(Spot::Header(key)) => section = Some(key),
            Some(Spot::Thread(id)) => threads.push((*id, (section, at))),
            None => {}
        }
    }
    threads
}

fn in_order(kept: &[Kept]) -> Vec<Kept> {
    let mut ends: Vec<usize> = Vec::new();
    let mut previous: Vec<Option<usize>> = Vec::with_capacity(kept.len());
    for (at, line) in kept.iter().enumerate() {
        let length = ends.partition_point(|end| kept[*end].after < line.after);
        previous.push(length.checked_sub(1).map(|before| ends[before]));
        match ends.get_mut(length) {
            Some(end) => *end = at,
            None => ends.push(at),
        }
    }
    let last = ends.last().copied();
    let mut longest: Vec<Kept> = std::iter::successors(last, |at| previous[*at])
        .map(|at| kept[at])
        .collect();
    longest.reverse();
    longest
}

pub fn first_kept(before: &[Option<Spot>], after: &[Option<Spot>], top: usize) -> Option<Kept> {
    let is_shown = |spot: &Option<Spot>| spot.is_some() && after.contains(spot);
    before.get(top).filter(|spot| is_shown(spot))?;
    let homes: HashMap<ThreadId, Home<'_>> = threads_of(after).into_iter().collect();
    let kept = threads_of(before).into_iter().filter_map(|(id, home)| {
        let (section, at) = homes.get(&id)?;
        (*section == home.0).then_some(Kept {
            before: home.1,
            after: *at,
        })
    });
    let kept: Vec<Kept> = kept.collect();
    let mut kept = in_order(&kept).into_iter();
    kept.find(|line| line.before >= top)
}
