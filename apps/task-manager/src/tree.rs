use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use ui_kit_gpui::table::Disclosure;

use crate::sample::{Identity, Process};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Column {
    Name,
    Pid,
    Started,
    Cpu,
    Memory,
    Disk,
    Gpu,
    GpuMemory,
    Network,
}

impl Column {
    pub const ALL: [Column; 9] = [
        Column::Name,
        Column::Pid,
        Column::Started,
        Column::Cpu,
        Column::Memory,
        Column::Disk,
        Column::Gpu,
        Column::GpuMemory,
        Column::Network,
    ];

    pub fn next(self) -> Column {
        let i = Self::ALL.iter().position(|c| *c == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn default_descending(self) -> bool {
        !matches!(self, Column::Name | Column::Pid)
    }

    pub fn label(self) -> &'static str {
        match self {
            Column::Name => "Name",
            Column::Pid => "PID",
            Column::Started => "Started",
            Column::Cpu => "CPU",
            Column::Memory => "Memory",
            Column::Disk => "Disk",
            Column::Gpu => "GPU",
            Column::GpuMemory => "GPU memory",
            Column::Network => "Network",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Column::Name => "name",
            Column::Pid => "pid",
            Column::Started => "started",
            Column::Cpu => "cpu",
            Column::Memory => "memory",
            Column::Disk => "disk",
            Column::Gpu => "gpu",
            Column::GpuMemory => "gpu_memory",
            Column::Network => "network",
        }
    }

    pub fn from_key(key: &str) -> Option<Column> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sort {
    pub column: Column,
    pub descending: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Sort {
            column: Column::Name,
            descending: false,
        }
    }
}

impl Sort {
    pub fn by(column: Column) -> Sort {
        Sort {
            column,
            descending: column.default_descending(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct VisibleRow {
    pub node: usize,
    pub depth: usize,
    pub disclosure: Disclosure,
}

#[derive(Default)]
pub struct Tree {
    pub nodes: Vec<Process>,
    lower_names: Vec<String>,
    children: Vec<Vec<usize>>,
    roots: Vec<usize>,
    pub parent: Vec<Option<usize>>,
}

impl Tree {
    pub fn build(nodes: Vec<Process>) -> Tree {
        let by_pid: HashMap<u32, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.pid, i))
            .collect();
        let mut parent: Vec<Option<usize>> = nodes
            .iter()
            .enumerate()
            .map(|(i, p)| {
                p.parent
                    .and_then(|pid| by_pid.get(&pid).copied())
                    .filter(|&j| j != i && nodes[j].id.start <= p.id.start)
            })
            .collect();
        break_cycles(&nodes, &mut parent);
        let mut children = vec![Vec::new(); nodes.len()];
        let mut roots = Vec::new();
        for (i, up) in parent.iter().enumerate() {
            match *up {
                Some(j) => children[j].push(i),
                None => roots.push(i),
            }
        }
        let lower_names = nodes.iter().map(|p| p.name.to_lowercase()).collect();
        Tree {
            nodes,
            lower_names,
            children,
            roots,
            parent,
        }
    }

    pub fn compare(
        &self,
        sort: Sort,
        previous: &HashMap<Identity, u32>,
        a: usize,
        b: usize,
    ) -> Ordering {
        let rank = |i: usize| previous.get(&self.nodes[i].id).copied().unwrap_or(u32::MAX);
        let (pa, pb) = (&self.nodes[a], &self.nodes[b]);
        let primary = match sort.column {
            Column::Name => self.lower_names[a].cmp(&self.lower_names[b]),
            Column::Pid => pa.id.pid.cmp(&pb.id.pid),
            Column::Started => pa.id.start.cmp(&pb.id.start),
            Column::Cpu => float(pa.cpu.map(f64::from), pb.cpu.map(f64::from)),
            Column::Memory => pa.memory.cmp(&pb.memory),
            Column::Disk => float(pa.disk, pb.disk),
            Column::Gpu => float(pa.gpu.map(f64::from), pb.gpu.map(f64::from)),
            Column::GpuMemory => pa.gpu_memory.cmp(&pb.gpu_memory),
            Column::Network => float(pa.network, pb.network),
        };
        let primary = if sort.descending {
            primary.reverse()
        } else {
            primary
        };
        primary
            .then_with(|| rank(a).cmp(&rank(b)))
            .then_with(|| pa.id.pid.cmp(&pb.id.pid))
    }

    pub fn sort(&mut self, sort: Sort, previous: &HashMap<Identity, u32>) {
        let mut roots = std::mem::take(&mut self.roots);
        let mut children = std::mem::take(&mut self.children);
        roots.sort_by(|a, b| self.compare(sort, previous, *a, *b));
        for list in &mut children {
            list.sort_by(|a, b| self.compare(sort, previous, *a, *b));
        }
        self.roots = roots;
        self.children = children;
    }

    pub fn order(&self) -> HashMap<Identity, u32> {
        let mut order = HashMap::with_capacity(self.nodes.len());
        let mut stack: Vec<usize> = self.roots.iter().rev().copied().collect();
        while let Some(i) = stack.pop() {
            order.insert(self.nodes[i].id, order.len() as u32);
            stack.extend(self.children[i].iter().rev());
        }
        order
    }

    pub fn flatten(&self, collapsed: &HashSet<Identity>) -> Vec<VisibleRow> {
        let mut rows = Vec::with_capacity(self.nodes.len());
        let mut stack: Vec<(usize, usize)> = self.roots.iter().rev().map(|&i| (i, 0)).collect();
        while let Some((i, depth)) = stack.pop() {
            let kids = &self.children[i];
            let disclosure = if kids.is_empty() {
                Disclosure::Leaf
            } else if collapsed.contains(&self.nodes[i].id) {
                Disclosure::Collapsed
            } else {
                stack.extend(kids.iter().rev().map(|&k| (k, depth + 1)));
                Disclosure::Expanded
            };
            rows.push(VisibleRow {
                node: i,
                depth,
                disclosure,
            });
        }
        rows
    }
}

fn break_cycles(nodes: &[Process], parent: &mut [Option<usize>]) {
    const NEW: u8 = 0;
    const ON_PATH: u8 = 1;
    const SETTLED: u8 = 2;
    let mut state = vec![NEW; parent.len()];
    let mut path = Vec::new();
    for first in 0..parent.len() {
        let mut cursor = Some(first);
        while let Some(i) = cursor {
            if state[i] != NEW {
                break;
            }
            state[i] = ON_PATH;
            path.push(i);
            cursor = parent[i];
        }
        if let Some(i) = cursor
            && state[i] == ON_PATH
            && let Some(at) = path.iter().position(|&k| k == i)
            && let Some(&root) = path[at..].iter().min_by_key(|&&k| nodes[k].id.pid)
        {
            parent[root] = None;
        }
        for k in path.drain(..) {
            state[k] = SETTLED;
        }
    }
}

fn float(a: Option<f64>, b: Option<f64>) -> Ordering {
    a.unwrap_or(-1.0).total_cmp(&b.unwrap_or(-1.0))
}
