mod filter;
mod multi;
mod nav;
mod rows;

use std::collections::{HashMap, HashSet};

use ui_kit_gpui::selection::Selection;

use crate::groups::{self, Group, GroupDef, Members};
use crate::sample::{Identity, Network, Process, Snapshot};
use crate::tree::{Sort, Tree};

pub use multi::Hidden;
pub use rows::{Row, RowKey, Section};

#[derive(Default)]
pub struct Totals {
    pub cpu: f32,
    pub memory_used: u64,
    pub memory_total: u64,
    pub disk: f64,
    pub gpu: Option<f32>,
    pub gpu_memory: Option<u64>,
    pub gpu_unreadable: usize,
    pub network: Option<f64>,
    pub network_state: Network,
}

#[derive(Default)]
pub struct Model {
    pub tree: Tree,
    pub rows: Vec<Row>,
    pub totals: Totals,
    pub sort: Sort,
    pub groups: Vec<Group>,
    pub members: Vec<Members>,
    pub generation: u64,
    selection: Selection<RowKey>,
    selected_index: usize,
    collapsed: HashSet<Identity>,
    group_collapsed: HashMap<u64, HashSet<Identity>>,
    all_collapsed: bool,
    order: HashMap<Identity, u32>,
    next_id: u64,
    filter: filter::Filter,
    group_hits: Vec<usize>,
}

impl Model {
    pub fn new(sort: Sort, defs: Vec<GroupDef>) -> Model {
        let mut model = Model {
            sort,
            ..Default::default()
        };
        for def in defs {
            let id = model.take_id();
            model.groups.push(Group::new(id, def));
        }
        model.relayout();
        model
    }

    fn take_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn apply(&mut self, snapshot: Snapshot) {
        self.totals = Totals {
            cpu: snapshot.cpu,
            memory_used: snapshot.memory_used,
            memory_total: snapshot.memory_total,
            disk: snapshot.disk,
            gpu: snapshot.gpu,
            gpu_memory: snapshot
                .gpu_memory
                .as_ref()
                .map(|list| list.iter().map(|m| m.dedicated).sum()),
            gpu_unreadable: snapshot.gpu_unreadable,
            network: snapshot.network,
            network_state: snapshot.network_state,
        };
        self.tree = Tree::build(snapshot.processes);
        let alive: HashSet<Identity> = self.tree.nodes.iter().map(|p| p.id).collect();
        self.collapsed.retain(|id| alive.contains(id));
        for set in self.group_collapsed.values_mut() {
            set.retain(|id| alive.contains(id));
        }
        self.relayout();
    }

    pub fn set_sort(&mut self, sort: Sort) {
        self.sort = sort;
        self.relayout();
    }

    fn relayout(&mut self) {
        let mut seen = HashSet::new();
        for g in &mut self.groups {
            g.name_issue = groups::name_issue(&g.def.name, &mut seen);
        }
        self.tree.sort(self.sort, &self.order);
        self.order = self.tree.order();
        self.members = self
            .groups
            .iter()
            .map(|g| {
                let mut m = Members::build(&self.tree, g);
                m.sort(&self.tree, self.sort, &self.order);
                m
            })
            .collect();
        self.refilter();
        self.refresh_rows();
    }

    fn refresh_rows(&mut self) {
        self.rows = self.flatten();
        self.generation += 1;
        self.reselect();
    }

    pub fn defs(&self) -> Vec<GroupDef> {
        self.groups.iter().map(|g| g.def.clone()).collect()
    }

    pub fn group(&self, id: u64) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }

    fn position(&self, id: u64) -> Option<usize> {
        self.groups.iter().position(|g| g.id == id)
    }

    pub fn add_group(&mut self, def: GroupDef) {
        let id = self.take_id();
        self.groups.push(Group::new(id, def));
        self.selection.set_focus(RowKey::Header(Section::Group(id)));
        self.relayout();
    }

    pub fn update_group(&mut self, id: u64, def: GroupDef) {
        if let Some(i) = self.position(id) {
            let old = &self.groups[i].def;
            let (collapsed, json) = (old.collapsed, old.json.clone());
            self.groups[i] = Group::new(
                id,
                GroupDef {
                    collapsed,
                    json,
                    ..def
                },
            );
            self.relayout();
        }
    }

    pub fn move_group(&mut self, id: u64, delta: isize) -> bool {
        let Some(i) = self.position(id) else {
            return false;
        };
        let j = i as isize + delta;
        if j < 0 || j as usize >= self.groups.len() {
            return false;
        }
        self.groups.swap(i, j as usize);
        self.relayout();
        true
    }

    pub fn delete_group(&mut self, id: u64) {
        let Some(i) = self.position(id) else {
            return;
        };
        self.groups.remove(i);
        self.group_collapsed.remove(&id);
        let next = self
            .groups
            .get(i)
            .map_or(Section::All, |g| Section::Group(g.id));
        self.selection.set_focus(RowKey::Header(next));
        self.relayout();
    }

    pub fn selected_group(&self) -> Option<u64> {
        match self.selection.focus() {
            Some(RowKey::Header(Section::Group(id))) => Some(*id),
            _ => None,
        }
    }

    pub fn process(&self, id: Identity) -> Option<&Process> {
        self.tree.nodes.iter().find(|p| p.id == id)
    }
}
