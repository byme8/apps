use gpui::{App, AppContext, Entity, Global};

use crate::model::AppModel;
use crate::platform;
use crate::session::coordinator::Coordinator;
use crate::settings::AppSettings;
use crate::ui;

struct Running {
    _model: Entity<AppModel>,
    _coordinator: Entity<Coordinator>,
}

impl Global for Running {}

pub fn start(settings: AppSettings, cx: &mut App) {
    let model = cx.new(|_| AppModel::new(settings));
    let coordinator = Coordinator::start(model.clone(), platform::platform(), cx);
    ui::tray::install(model.clone(), cx);
    ui::hud::install(model.clone(), cx);
    if model.read(cx).installed_models.is_empty() {
        coordinator.update(cx, |coordinator, cx| coordinator.open_settings(cx));
    }
    cx.set_global(Running {
        _model: model,
        _coordinator: coordinator,
    });
}
