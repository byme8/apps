mod overlay;

use std::panic;
use std::sync::OnceLock;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, SharedString, Window,
};

pub use overlay::overlay;

#[derive(Clone, Debug)]
pub struct InspectEntry {
    pub name: SharedString,
    pub bounds: Bounds<Pixels>,
    pub clip: Bounds<Pixels>,
    pub depth: usize,
    pub parent: Option<usize>,
    pub mark: bool,
    pub layer: bool,
    pub layer_root: Option<usize>,
}

#[derive(Default)]
pub struct InspectRegistry {
    pub enabled: bool,
    current: Vec<InspectEntry>,
    stack: Vec<usize>,
}

impl Global for InspectRegistry {}

impl InspectRegistry {
    fn record(
        &mut self,
        name: SharedString,
        bounds: Bounds<Pixels>,
        clip: Bounds<Pixels>,
        mark: bool,
        layer: bool,
    ) -> usize {
        let index = self.current.len();
        let parent = self.stack.last().copied();
        let inherited = parent.and_then(|p| self.current[p].layer_root);
        self.current.push(InspectEntry {
            name,
            bounds,
            clip,
            depth: self.stack.len(),
            parent,
            mark,
            layer,
            layer_root: if layer { Some(index) } else { inherited },
        });
        index
    }
}

pub const REPORT_VARIABLE: &str = "UI_KIT_INSPECT_REPORT";

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum DevView {
    #[default]
    Off,
    Structure,
    Issues,
}

impl DevView {
    pub const VARIABLE: &str = "UI_KIT_INSPECT";

    pub fn from_env() -> Self {
        match std::env::var(Self::VARIABLE)
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "structure" => Self::Structure,
            "issues" => Self::Issues,
            _ => Self::Off,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Structure,
            Self::Structure => Self::Issues,
            Self::Issues => Self::Off,
        }
    }
}

fn report_requested() -> bool {
    static SET: OnceLock<bool> = OnceLock::new();
    *SET.get_or_init(|| std::env::var_os(REPORT_VARIABLE).is_some()) || crate::snapshot::requested()
}

pub fn begin_frame(enabled: bool, cx: &mut App) {
    let reg = cx.default_global::<InspectRegistry>();
    reg.enabled = enabled || report_requested();
    reg.current.clear();
    reg.stack.clear();
}

pub fn mark(window: &Window, cx: &mut App, name: impl Into<SharedString>, bounds: Bounds<Pixels>) {
    if !cx
        .try_global::<InspectRegistry>()
        .is_some_and(|r| r.enabled)
    {
        return;
    }
    let clip = window.content_mask().bounds;
    cx.global_mut::<InspectRegistry>()
        .record(name.into(), bounds, clip, true, false);
}

pub fn entries(cx: &App) -> &[InspectEntry] {
    cx.try_global::<InspectRegistry>()
        .map_or(&[], |r| r.current.as_slice())
}

pub struct Inspect {
    name: SharedString,
    child: AnyElement,
    layer: bool,
}

impl Inspect {
    pub fn layer(mut self) -> Self {
        self.layer = true;
        self
    }
}

pub fn named(name: impl Into<SharedString>, child: impl IntoElement) -> Inspect {
    Inspect {
        name: name.into(),
        child: child.into_any_element(),
        layer: false,
    }
}

pub trait InspectExt: IntoElement {
    fn inspect_as(self, name: impl Into<SharedString>) -> Inspect {
        named(name, self)
    }
}

impl<E: IntoElement> InspectExt for E {}

impl Element for Inspect {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let clip = window.content_mask().bounds;
        let pushed = cx
            .try_global::<InspectRegistry>()
            .is_some_and(|r| r.enabled);
        if pushed {
            let reg = cx.global_mut::<InspectRegistry>();
            let index = reg.record(self.name.clone(), bounds, clip, false, self.layer);
            reg.stack.push(index);
        }
        self.child.prepaint(window, cx);
        if pushed {
            cx.global_mut::<InspectRegistry>().stack.pop();
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
