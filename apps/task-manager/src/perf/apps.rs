use std::collections::{HashMap, VecDeque};

use gpui::SharedString;

use super::prune;
use super::units::Unit;

pub const BANDS: usize = 8;
pub const OTHER: &str = "Other";
const RETAIN_RANK: usize = BANDS + 2;
const EVICT_STREAK: u32 = 3;
const EVICT_MARGIN: u64 = 125;

pub struct Reading {
    pub pid: u32,
    pub name: SharedString,
    pub value: u64,
    pub extra: Option<u64>,
}

pub struct AppNow {
    pub name: SharedString,
    pub total: u64,
    pub processes: Vec<Reading>,
}

type Sample = HashMap<SharedString, (u64, usize)>;

#[derive(Default)]
pub struct Apps {
    history: VecDeque<(f64, Sample)>,
    pub now: Vec<AppNow>,
    pub bands: Vec<SharedString>,
    slots: HashMap<SharedString, usize>,
    streaks: HashMap<SharedString, u32>,
    pub used: u64,
    pub unreadable: usize,
    pub unit: Unit,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum BandKey {
    App(SharedString),
    Other,
}

pub struct BandSeries {
    pub name: SharedString,
    pub slot: usize,
    pub other: bool,
    pub values: Vec<f64>,
}

impl BandSeries {
    pub fn key(&self) -> BandKey {
        if self.other {
            BandKey::Other
        } else {
            BandKey::App(self.name.clone())
        }
    }
}

impl Apps {
    pub fn new(unit: Unit) -> Apps {
        Apps {
            unit,
            ..Apps::default()
        }
    }

    pub fn record(&mut self, t: f64, lead: f64, readings: Vec<Reading>, unreadable: usize) {
        let mut by_app: HashMap<SharedString, Vec<Reading>> = HashMap::new();
        for r in readings.into_iter().filter(|r| r.value > 0) {
            by_app.entry(r.name.clone()).or_default().push(r);
        }
        let mut now: Vec<AppNow> = by_app
            .into_iter()
            .map(|(name, mut processes)| {
                processes.sort_by(|a, b| b.value.cmp(&a.value).then(a.pid.cmp(&b.pid)));
                let total = processes.iter().map(|p| p.value).sum();
                AppNow {
                    name,
                    total,
                    processes,
                }
            })
            .collect();
        now.sort_by(|a, b| b.total.cmp(&a.total).then(a.name.cmp(&b.name)));
        self.update_members(&now);
        self.used = now.iter().map(|a| a.total).sum();
        self.unreadable = unreadable;
        let sample = now
            .iter()
            .map(|a| (a.name.clone(), (a.total, a.processes.len())))
            .collect();
        self.history.push_back((t, sample));
        prune(&mut self.history, t, lead);
        self.now = now;
    }

    fn update_members(&mut self, now: &[AppNow]) {
        let rank = |n: &SharedString| now.iter().position(|a| a.name == *n);
        let mut members: Vec<SharedString> = self
            .bands
            .iter()
            .filter(|n| rank(n).is_some_and(|r| r < RETAIN_RANK))
            .cloned()
            .collect();
        let top: Vec<&AppNow> = now
            .iter()
            .take(BANDS)
            .filter(|a| !members.contains(&a.name))
            .collect();
        self.streaks = top
            .iter()
            .map(|a| {
                (
                    a.name.clone(),
                    self.streaks.get(&a.name).map_or(1, |s| s + 1),
                )
            })
            .collect();
        for a in top {
            if members.len() >= BANDS {
                let lowest = (0..members.len()).max_by_key(|&i| rank(&members[i]));
                let Some(i) = lowest else { continue };
                let floor = rank(&members[i]).map_or(0, |r| now[r].total);
                let held = self.streaks[&a.name] >= EVICT_STREAK;
                if !held && a.total.saturating_mul(100) < floor.saturating_mul(EVICT_MARGIN) {
                    continue;
                }
                members.remove(i);
            }
            members.push(a.name.clone());
            self.streaks.remove(&a.name);
        }
        let changed =
            members.len() != self.bands.len() || members.iter().any(|n| !self.bands.contains(n));
        self.slots.retain(|n, _| members.contains(n));
        for n in &members {
            if !self.slots.contains_key(n) {
                let free = (0..BANDS)
                    .find(|s| !self.slots.values().any(|v| v == s))
                    .unwrap_or_default();
                self.slots.insert(n.clone(), free);
            }
        }
        if changed {
            members.sort_by_key(rank);
            self.bands = members;
        }
    }

    pub fn times(&self) -> Vec<f64> {
        self.history.iter().map(|p| p.0).collect()
    }

    pub fn series(&self) -> Vec<BandSeries> {
        let value = |name: &SharedString| -> Vec<f64> {
            self.history
                .iter()
                .map(|(_, apps)| apps.get(name).map_or(0.0, |a| self.unit.display(a.0)))
                .collect()
        };
        let mut out: Vec<BandSeries> = self
            .bands
            .iter()
            .map(|name| BandSeries {
                name: name.clone(),
                slot: self.slots.get(name).copied().unwrap_or_default(),
                other: false,
                values: value(name),
            })
            .collect();
        let other: Vec<f64> = self
            .history
            .iter()
            .map(|(_, apps)| self.others(apps).map(|a| self.unit.display(a.1.0)).sum())
            .collect();
        if other.iter().any(|&v| v > 0.0) {
            out.push(BandSeries {
                name: OTHER.into(),
                slot: 0,
                other: true,
                values: other,
            });
        }
        out
    }

    fn others<'a>(
        &'a self,
        apps: &'a Sample,
    ) -> impl Iterator<Item = (&'a SharedString, &'a (u64, usize))> {
        apps.iter().filter(|(name, _)| !self.bands.contains(name))
    }

    pub fn at(&self, sample: usize, name: &SharedString) -> (u64, usize) {
        self.history
            .get(sample)
            .and_then(|(_, apps)| apps.get(name).copied())
            .unwrap_or_default()
    }

    pub fn other_at(&self, sample: usize) -> Vec<(SharedString, u64)> {
        let Some((_, apps)) = self.history.get(sample) else {
            return Vec::new();
        };
        let mut list: Vec<(SharedString, u64)> = self
            .others(apps)
            .map(|(name, a)| (name.clone(), a.0))
            .collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        list
    }

    pub fn others_now(&self) -> impl Iterator<Item = &AppNow> {
        self.now.iter().filter(|a| !self.bands.contains(&a.name))
    }
}
