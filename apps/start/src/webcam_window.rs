use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, RenderImage, SharedString, Subscription,
    Task, Window, px, size,
};
use ui_kit_gpui::chrome::TitleBarState;
use ui_kit_gpui::menu::ContextMenu;

use crate::mic_test::{self, Listen, Mic};
use crate::settings::Shared;
use crate::webcam::{self, Capture};
use crate::webcam_frame::{CamError, Camera, Frame};
use crate::webcam_window_feed::{feed_loop, meter_loop};
use crate::webcam_window_picker::Anchors;

const WIDTH: f32 = 720.0;
const HEIGHT: f32 = 541.0;
const MIN_WIDTH: f32 = 480.0;
const MIN_HEIGHT: f32 = 520.0;
pub const TITLE: &str = "Webcam and microphone";

pub fn open(cx: &mut App) {
    let Some(shared) = cx.try_global::<Shared>() else {
        return;
    };
    let (launcher, existing) = (shared.launcher, shared.webcam);
    let _ = launcher.update(cx, |_, window, _| crate::window_ctl::hide(window));
    if let Some(handle) = existing
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        return;
    }
    let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    let opened = cx.open_window(
        ui_kit_gpui::chrome::window_options(TITLE, bounds, size(px(MIN_WIDTH), px(MIN_HEIGHT))),
        view,
    );
    if let Ok(handle) = opened {
        cx.global_mut::<Shared>().webcam = Some(handle);
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    }
    cx.activate(true);
}

pub fn view(window: &mut Window, cx: &mut App) -> Entity<WebcamWindow> {
    cx.new(|cx| WebcamWindow::new(window, cx))
}

pub enum CamState {
    Starting,
    NoCamera,
    Denied,
    Failed(SharedString),
    Live,
}

pub enum PhotoNote {
    Saved(PathBuf),
    Failed(SharedString),
}

pub enum MicState {
    Starting,
    NoMic,
    Denied,
    Failed(SharedString),
    Live(Listen),
}

pub struct WebcamWindow {
    pub title: TitleBarState,
    pub focus: FocusHandle,
    pub cameras: Vec<Camera>,
    pub camera: usize,
    pub cam: CamState,
    pub image: Option<Arc<RenderImage>>,
    pub last: Option<Arc<Frame>>,
    pub photo: Option<PhotoNote>,
    pub mics: Vec<Mic>,
    pub mic: usize,
    pub listen: MicState,
    pub level: f32,
    pub menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub anchors: Anchors,
    capture: Option<Capture>,
    feed: Option<Task<()>>,
    cam_run: u64,
    pub mic_run: u64,
    _tick: Task<()>,
    _events: Vec<Subscription>,
}

impl WebcamWindow {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| {
            let _ = this.update(cx, |w, cx| w.release(cx));
            true
        });
        let tick = cx.spawn_in(window, async move |this, cx| meter_loop(this, cx).await);
        let w = Self {
            title: TitleBarState::default(),
            focus: cx.focus_handle(),
            cameras: Vec::new(),
            camera: 0,
            cam: CamState::Starting,
            image: None,
            last: None,
            photo: None,
            mics: Vec::new(),
            mic: 0,
            listen: MicState::Starting,
            level: 0.0,
            menu: None,
            anchors: Anchors::default(),
            capture: None,
            feed: None,
            cam_run: 0,
            mic_run: 0,
            _tick: tick,
            _events: vec![ui_kit_gpui::frame::follow(window, cx)],
        };
        window.focus(&w.focus, cx);
        let found = cx
            .background_executor()
            .spawn(async { (webcam::cameras(), mic_test::inputs()) });
        cx.spawn_in(window, async move |this, cx| {
            let (cameras, mics) = found.await;
            this.update_in(cx, |w, window, cx| {
                w.mic = mics.iter().position(|m| m.default).unwrap_or(0);
                w.mics = mics;
                w.start_mic(cx);
                match cameras {
                    Ok(cameras) => {
                        w.cameras = cameras;
                        w.start_camera(window, cx);
                    }
                    Err(e) => w.cam = cam_error(e),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        w
    }

    pub fn release(&mut self, cx: &mut Context<Self>) {
        self.feed = None;
        self.cam_run += 1;
        self.mic_run += 1;
        let capture = self.capture.take();
        let listen = std::mem::replace(&mut self.listen, MicState::NoMic);
        cx.background_executor()
            .spawn(async move { drop((capture, listen)) })
            .detach();
    }

    pub fn start_camera(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.feed = None;
        self.cam_run += 1;
        let run = self.cam_run;
        let old = self.capture.take();
        self.last = None;
        if let Some(old) = self.image.take() {
            let _ = window.drop_image(old);
        }
        let Some(id) = self.cameras.get(self.camera).map(|c| c.id.clone()) else {
            self.cam = CamState::NoCamera;
            return cx.notify();
        };
        self.cam = CamState::Starting;
        let started = cx.background_executor().spawn(async move {
            drop(old);
            webcam::start(&id)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = started.await;
            let stale = this.update_in(cx, |w, window, cx| {
                if w.cam_run != run {
                    return result.ok().map(|(capture, _)| capture);
                }
                match result {
                    Ok((capture, frames)) => {
                        w.capture = Some(capture);
                        w.cam = CamState::Live;
                        w.feed = Some(cx.spawn_in(window, async move |this, cx| {
                            feed_loop(this, frames, cx).await
                        }));
                    }
                    Err(e) => w.cam = cam_error(e),
                }
                cx.notify();
                None
            });
            if let Ok(Some(capture)) = stale {
                cx.background_executor()
                    .spawn(async move { drop(capture) })
                    .detach();
            }
        })
        .detach();
        cx.notify();
    }

    pub fn pick_camera(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index != self.camera || !matches!(self.cam, CamState::Live) {
            self.camera = index;
            self.start_camera(window, cx);
        }
    }

    pub fn take_photo(&mut self, cx: &mut Context<Self>) {
        let Some(frame) = self.last.clone() else {
            return;
        };
        let saving = cx
            .background_executor()
            .spawn(async move { crate::photo::save(&frame) });
        cx.spawn(async move |this, cx| {
            let note = match saving.await {
                Ok(path) => PhotoNote::Saved(path),
                Err(e) => PhotoNote::Failed(format!("Photo not saved: {e}").into()),
            };
            this.update(cx, |w, cx| {
                w.photo = Some(note);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn show_frame(&mut self, image: Arc<RenderImage>, frame: Frame, window: &mut Window) {
        if let Some(old) = self.image.replace(image) {
            let _ = window.drop_image(old);
        }
        self.last = Some(Arc::new(frame));
    }
}

fn cam_error(e: CamError) -> CamState {
    match e {
        CamError::Denied => CamState::Denied,
        CamError::Failed(msg) => CamState::Failed(msg.into()),
    }
}
