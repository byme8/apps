use std::sync::Arc;
use std::time::Duration;

use gpui::{AsyncWindowContext, Context, RenderImage, WeakEntity};
use image::{Frame as ImageFrame, RgbaImage};

use crate::mic_test::Listen;
use crate::webcam_frame::Frame;
use crate::webcam_window::{MicState, WebcamWindow};

const METER_TICK: Duration = Duration::from_millis(33);

fn mirrored(frame: &Frame) -> Option<Arc<RenderImage>> {
    let row = frame.width as usize * 4;
    let mut out = vec![0u8; frame.bgra.len()];
    for (src, dst) in frame.bgra.chunks_exact(row).zip(out.chunks_exact_mut(row)) {
        for (s, d) in src
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst.as_chunks_mut::<4>().0.iter_mut().rev())
        {
            d.copy_from_slice(s);
        }
    }
    let buffer = RgbaImage::from_raw(frame.width, frame.height, out)?;
    Some(Arc::new(RenderImage::new([ImageFrame::new(buffer)])))
}

pub async fn feed_loop(
    this: WeakEntity<WebcamWindow>,
    frames: flume::Receiver<Frame>,
    cx: &mut AsyncWindowContext,
) {
    while let Ok(frame) = frames.recv_async().await {
        let built = cx
            .background_executor()
            .spawn(async move { (mirrored(&frame), frame) })
            .await;
        let (Some(image), frame) = built else {
            continue;
        };
        let shown = this.update_in(cx, |w, window, cx| {
            w.show_frame(image, frame, window);
            cx.notify();
        });
        if shown.is_err() {
            return;
        }
    }
}

impl WebcamWindow {
    pub fn start_mic(&mut self, cx: &mut Context<Self>) {
        self.mic_run += 1;
        let run = self.mic_run;
        let old = std::mem::replace(&mut self.listen, MicState::NoMic);
        self.level = 0.0;
        let Some(id) = self.mics.get(self.mic).map(|m| m.id.clone()) else {
            cx.background_executor()
                .spawn(async move { drop(old) })
                .detach();
            return;
        };
        self.listen = MicState::Starting;
        let started = cx.background_executor().spawn(async move {
            drop(old);
            Listen::start(Some(&id))
        });
        cx.spawn(async move |this, cx| {
            let result = started.await;
            let stale = this.update(cx, |w, cx| {
                if w.mic_run != run {
                    return result.ok();
                }
                w.listen = match result {
                    Ok(listen) => MicState::Live(listen),
                    Err(e) if e.to_lowercase().contains("denied") => MicState::Denied,
                    Err(e) => MicState::Failed(e.into()),
                };
                cx.notify();
                None
            });
            if let Ok(Some(listen)) = stale {
                cx.background_executor()
                    .spawn(async move { drop(listen) })
                    .detach();
            }
        })
        .detach();
    }

    pub fn pick_mic(&mut self, index: usize, cx: &mut Context<Self>) {
        if index != self.mic {
            self.mic = index;
            self.start_mic(cx);
            cx.notify();
        }
    }
}

pub async fn meter_loop(this: WeakEntity<WebcamWindow>, cx: &mut AsyncWindowContext) {
    loop {
        cx.background_executor().timer(METER_TICK).await;
        let alive = this.update(cx, |w, cx| {
            if let MicState::Live(listen) = &w.listen {
                w.level = listen.level();
                cx.notify();
            }
        });
        if alive.is_err() {
            return;
        }
    }
}
