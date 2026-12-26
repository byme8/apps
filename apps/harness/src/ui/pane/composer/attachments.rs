use std::path::Path;

use gpui::{Context, ScrollHandle, Window, prelude::*};
use ui_kit_gpui::text_field::TextFieldEvent;

use super::intake::{Added, Rules, Source, TOO_MANY};
use crate::thread::message::{ImageFile, Picture};
use crate::ui::cite::sent::Drawn;
use crate::ui::pane::Pane;
use crate::ui::shell::Shell;

const IMAGES_MAX: usize = 20;

pub enum Look {
    Unread,
    Reading,
    Drawn(Drawn),
    Broken,
}

pub struct Attached {
    pub id: u64,
    pub file: ImageFile,
    pub look: Look,
}

#[derive(Default)]
pub struct Attachments {
    images: Vec<Attached>,
    problem: Option<String>,
    counted: u64,
    adding: usize,
    adding_images: usize,
    send_after: bool,
    pub(super) scroll: ScrollHandle,
}

impl Attachments {
    pub fn new(files: Vec<ImageFile>) -> Self {
        let mut attachments = Self::default();
        attachments.give_back(files);
        attachments
    }

    fn attached(&mut self, file: ImageFile) -> Attached {
        self.counted += 1;
        Attached {
            id: self.counted,
            file,
            look: Look::Unread,
        }
    }

    pub fn give_back(&mut self, files: Vec<ImageFile>) {
        let given: Vec<_> = files.into_iter().map(|file| self.attached(file)).collect();
        self.images.splice(0..0, given);
    }

    pub fn take(&mut self) -> Vec<ImageFile> {
        self.problem = None;
        let images = std::mem::take(&mut self.images);
        images.into_iter().map(|image| image.file).collect()
    }

    pub fn files(&self) -> Vec<ImageFile> {
        self.images.iter().map(|image| image.file.clone()).collect()
    }

    pub fn images(&self) -> &[Attached] {
        &self.images
    }

    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }

    pub fn is_adding(&self) -> bool {
        self.adding > 0
    }

    pub fn is_adding_images(&self) -> bool {
        self.adding_images > 0
    }

    pub fn wait_to_send(&mut self, waits: bool) {
        self.send_after = waits;
    }

    fn find(&mut self, id: u64) -> Option<&mut Attached> {
        self.images.iter_mut().find(|image| image.id == id)
    }
}

impl Pane {
    pub fn is_adding(&self) -> bool {
        self.composer.attachments.is_adding()
    }

    pub(super) fn attach(
        &mut self,
        sources: Vec<Source>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(data) = self.images.parent().map(Path::to_path_buf) else {
            return;
        };
        let rules = Rules {
            data,
            thread: self.thread.id,
            roots: self.roots.clone(),
            agent: self.thread.agent().to_string(),
            takes_images: self.harness.as_ref().is_none_or(|harness| harness.images),
        };
        let images = usize::from(sources.iter().any(Source::looks_like_image));
        let attachments = &mut self.composer.attachments;
        attachments.problem = None;
        attachments.adding += 1;
        attachments.adding_images += images;
        let room = IMAGES_MAX.saturating_sub(attachments.images.len());
        let adding = cx.background_spawn(async move { rules.take_in(sources, room) });
        cx.spawn_in(window, async move |pane, cx| {
            let added = adding.await;
            let files: Vec<_> = added.iter().filter_map(Added::file).cloned().collect();
            let _ = cx.update(|window, cx| {
                let shown = pane.update(cx, |pane, cx| {
                    let attachments = &mut pane.composer.attachments;
                    attachments.adding -= 1;
                    attachments.adding_images -= images;
                    pane.show_added(added, window, cx);
                });
                if shown.is_err()
                    && let Some(shell) = window.root::<Shell>().flatten()
                {
                    shell.update(cx, |shell, _| shell.discard_unshown(&files));
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn show_added(&mut self, added: Vec<Added>, window: &mut Window, cx: &mut Context<Self>) {
        let attachments = &mut self.composer.attachments;
        let mut mentions = Vec::new();
        let mut surplus = Vec::new();
        for added in added {
            match added {
                Added::Image(file) if attachments.images.len() >= IMAGES_MAX => {
                    surplus.push(file);
                    attachments.problem = Some(TOO_MANY.to_string());
                }
                Added::Image(file) => {
                    let attached = attachments.attached(file);
                    attachments.images.push(attached);
                }
                Added::Mention(mention) => mentions.push(mention),
                Added::Refused(problem) => attachments.problem = Some(problem),
            }
        }
        attachments.scroll.scroll_to_bottom();
        let sends = !attachments.is_adding() && std::mem::take(&mut attachments.send_after);
        let sends = sends && attachments.problem.is_none();
        Self::discard_images(surplus, cx);
        if !mentions.is_empty() {
            self.mention(&mentions.join(" "), window, cx);
        }
        self.unsent_changed(cx);
        if !self.composer.is_blank(cx) {
            self.wake(cx);
        }
        if sends {
            let field = &self.composer.field;
            field.update(cx, |_, cx| cx.emit(TextFieldEvent::Submit));
        }
    }

    fn mention(&mut self, mentions: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.composer.field.update(cx, |field, cx| {
            let caret = field.cursor();
            let before = field.text().get(..caret).unwrap_or_default();
            let is_apart = before.chars().next_back().is_none_or(char::is_whitespace);
            let gap = if is_apart { "" } else { " " };
            field.replace(caret..caret, &format!("{gap}{mentions} "), window, cx);
        });
    }

    pub fn read_images(&mut self, cx: &mut Context<Self>) {
        for image in &mut self.composer.attachments.images {
            if !matches!(image.look, Look::Unread) {
                continue;
            }
            image.look = Look::Reading;
            let id = image.id;
            let path = self.images.join(&image.file.0);
            let reading = cx.background_spawn(async move {
                let picture = Picture::read(&path)?;
                Drawn::new(&picture)
            });
            cx.spawn(async move |pane, cx| {
                let look = reading.await.map_or(Look::Broken, Look::Drawn);
                let _ = pane.update(cx, |pane, cx| {
                    if let Some(image) = pane.composer.attachments.find(id) {
                        image.look = look;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub(super) fn remove_image(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let attachments = &mut self.composer.attachments;
        let Some(at) = attachments.images.iter().position(|image| image.id == id) else {
            return;
        };
        let Attached { file, .. } = attachments.images.remove(at);
        attachments.problem = None;
        Self::discard_images(vec![file], cx);
        self.focus_message(window, cx);
        self.unsent_changed(cx);
    }
}
