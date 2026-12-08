use gpui::{Context, Pixels, Point, SharedString, Window};
use ui_kit_gpui::menu::MenuItem;

use super::apps::BandKey;
use crate::end_actions::EndKind;
use crate::model::{RowKey, Section};
use crate::sample::Identity;
use crate::shell::Shell;

type Run = Box<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

impl Shell {
    fn app_processes(&self, name: &SharedString) -> Vec<Identity> {
        let Some(app) = self
            .perf
            .shown_apps()
            .and_then(|a| a.now.iter().find(|a| a.name == *name))
        else {
            return Vec::new();
        };
        app.processes
            .iter()
            .filter_map(|r| self.model.tree.nodes.iter().find(|p| p.id.pid == r.pid))
            .map(|p| p.id)
            .collect()
    }

    fn end_app(
        &mut self,
        name: &SharedString,
        kind: EndKind,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ids = self.app_processes(name);
        let resolved = match ids.as_slice() {
            [] => None,
            [id] => self.resolve(RowKey::Process(Section::All, *id), kind),
            _ => self.resolve_many(&ids, kind),
        };
        self.open_end(resolved, w, cx);
    }

    pub fn open_app_menu(
        &mut self,
        band: BandKey,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let BandKey::App(name) = band else {
            return;
        };
        let ids = self.app_processes(&name);
        if ids.is_empty() {
            return;
        }
        let first = ids[0];
        let has_path = self.model.process(first).is_some_and(|p| !p.exe.is_empty());
        let this = cx.entity().downgrade();
        let item = |label: &'static str, enabled: bool, run: Run| {
            let this = this.clone();
            MenuItem::action(label, enabled, move |window, cx| {
                let _ = this.update(cx, |shell, cx| run(shell, window, cx));
            })
        };
        let end = |kind: EndKind| -> Run {
            let name = name.clone();
            Box::new(move |s, w, cx| s.end_app(&name, kind, w, cx))
        };
        let pin = name.clone();
        let items = vec![
            item("End task...", true, end(EndKind::Task)),
            item("End process tree...", true, end(EndKind::Tree)),
            MenuItem::separator(),
            item(
                "Open file location",
                has_path,
                Box::new(move |s, _, cx| s.open_location(first, cx)),
            ),
            MenuItem::separator(),
            item(
                "Pin as group...",
                !self.restarting,
                Box::new(move |s, w, cx| s.pin(&pin, w, cx)),
            ),
        ];
        self.show_menu(items, at, window, cx);
    }
}
