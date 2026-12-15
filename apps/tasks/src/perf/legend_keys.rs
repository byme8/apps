use super::Perf;
use super::apps::BandKey;

impl Perf {
    pub fn toggle_band(&mut self, key: &BandKey) {
        if !self.expanded.remove(key) {
            self.expanded.insert(key.clone());
        }
    }

    pub fn legend_key(&mut self, open: bool) -> bool {
        if self.shown_apps().is_none() {
            return false;
        }
        let Some(name) = self.legend_selected.clone() else {
            return false;
        };
        if open == self.expanded.contains(&name) {
            return false;
        }
        self.toggle_band(&name);
        true
    }
}
