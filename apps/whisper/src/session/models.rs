use std::path::PathBuf;
use std::time::Instant;

use gpui::Context;

use crate::session::coordinator::{Coordinator, blocking};
use crate::transcription::catalog;
use crate::transcription::{
    CancelToken, DEFAULT_MODEL_ID, DownloadError, DownloadProgress, Transcriber, download,
};

enum DownloadMessage {
    Progress(DownloadProgress),
    Done(Result<PathBuf, DownloadError>),
}

impl Coordinator {
    pub(super) fn refresh_installed(&mut self, cx: &mut Context<Self>) -> Vec<String> {
        let installed: Vec<String> = catalog::installed()
            .iter()
            .map(|info| info.id.to_owned())
            .collect();
        self.model.update(cx, |model, cx| {
            if model.installed_models != installed {
                model.installed_models = installed.clone();
                cx.notify();
            }
        });
        installed
    }

    pub(super) fn activate_initial(&mut self, cx: &mut Context<Self>) {
        let installed = self.refresh_installed(cx);
        let configured = self
            .settings(cx)
            .model_id
            .filter(|id| installed.contains(id));
        let chosen = configured
            .or_else(|| installed.iter().find(|id| *id == DEFAULT_MODEL_ID).cloned())
            .or_else(|| installed.first().cloned());
        match chosen {
            Some(id) => self.activate(id, cx),
            None => self.unload(cx),
        }
    }

    pub(super) fn unload(&mut self, cx: &mut Context<Self>) {
        self.load_id += 1;
        if let Ok(mut slot) = self.transcriber.lock() {
            *slot = None;
        }
        self.model.update(cx, |model, cx| {
            model.backend = None;
            cx.notify();
        });
        if self.settings(cx).model_id.is_some() {
            self.change_settings(cx, |settings| settings.model_id = None);
        }
        self.update_readiness(cx);
    }

    pub(super) fn activate(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(info) = catalog::find(&id).filter(|info| catalog::is_installed(info)) else {
            self.set_notice(Some(format!("Model {id} is not installed.")), cx);
            return;
        };
        self.unload(cx);
        let chosen = id.clone();
        self.change_settings(cx, move |settings| settings.model_id = Some(chosen));
        let load = self.load_id;
        let path = catalog::model_path(info);
        cx.spawn(async move |this, cx| {
            let started = Instant::now();
            let result = blocking(move || Transcriber::load(&path)).await;
            let _ = this.update(cx, |this, cx| {
                if this.load_id != load {
                    return;
                }
                match result {
                    Some(Ok(transcriber)) => {
                        let backend = transcriber.backend();
                        eprintln!(
                            "whisper: loaded {id} on {} in {:?}",
                            backend.label(),
                            started.elapsed()
                        );
                        if let Ok(mut slot) = this.transcriber.lock() {
                            *slot = Some(transcriber);
                        }
                        this.model.update(cx, |model, cx| {
                            model.backend = Some(backend);
                            cx.notify();
                        });
                    }
                    Some(Err(error)) => {
                        this.set_notice(Some(format!("Model {id} could not load: {error}")), cx)
                    }
                    None => this.set_notice(Some(format!("Model {id} could not load.")), cx),
                }
                this.update_readiness(cx);
            });
        })
        .detach();
    }

    pub(super) fn download(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(info) = catalog::find(&id) else {
            return;
        };
        if self.downloads.contains_key(&id) {
            return;
        }
        let token = CancelToken::default();
        self.downloads.insert(id.clone(), token.clone());
        self.set_progress(&id, Some(DownloadProgress::default()), cx);
        let (sender, receiver) = flume::unbounded();
        std::thread::spawn(move || {
            let progress = sender.clone();
            let result = download(info, &token, &mut |update| {
                let _ = progress.send(DownloadMessage::Progress(update));
            });
            let _ = sender.send(DownloadMessage::Done(result));
        });
        cx.spawn(async move |this, cx| {
            while let Ok(first) = receiver.recv_async().await {
                let message = receiver.drain().last().unwrap_or(first);
                let finished = this.update(cx, |this, cx| match message {
                    DownloadMessage::Progress(progress) => {
                        this.set_progress(&id, Some(progress), cx);
                        false
                    }
                    DownloadMessage::Done(result) => {
                        this.finish_download(&id, result, cx);
                        true
                    }
                });
                if finished.unwrap_or(true) {
                    break;
                }
            }
        })
        .detach();
    }

    fn set_progress(
        &mut self,
        id: &str,
        progress: Option<DownloadProgress>,
        cx: &mut Context<Self>,
    ) {
        self.model.update(cx, |model, cx| {
            match progress {
                Some(progress) => model.downloads.insert(id.to_owned(), progress),
                None => model.downloads.remove(id),
            };
            cx.notify();
        });
    }

    fn finish_download(
        &mut self,
        id: &str,
        result: Result<PathBuf, DownloadError>,
        cx: &mut Context<Self>,
    ) {
        self.downloads.remove(id);
        self.set_progress(id, None, cx);
        self.refresh_installed(cx);
        match result {
            Ok(_) => {
                eprintln!("whisper: downloaded {id}");
                if self.model.read(cx).backend.is_none() {
                    self.activate(id.to_owned(), cx);
                }
            }
            Err(DownloadError::Cancelled) => {}
            Err(error) => self.set_notice(Some(format!("Download of {id} failed: {error}")), cx),
        }
    }

    pub(super) fn delete_model(&mut self, id: String, cx: &mut Context<Self>) {
        if let Some(token) = self.downloads.get(&id) {
            token.cancel();
        }
        let Some(info) = catalog::find(&id) else {
            return;
        };
        let was_active = self.settings(cx).model_id.as_deref() == Some(id.as_str());
        if was_active {
            self.unload(cx);
        }
        if let Err(error) = catalog::delete(info) {
            self.set_notice(
                Some(format!("Model {id} could not be deleted: {error}")),
                cx,
            );
        }
        self.refresh_installed(cx);
        if was_active {
            self.activate_initial(cx);
        }
    }
}
