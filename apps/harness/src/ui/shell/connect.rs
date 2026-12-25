use std::sync::Arc;

use flume::Receiver;
use gpui::{AsyncApp, Context, Entity, WeakEntity, prelude::*};

use super::Shell;
use crate::harness::names::Names;
use crate::harness::{Harness, NotReady};
use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::{Event, Failure};
use crate::server::manual::ManualEvent;
use crate::server::runtime::{self, Survey};
use crate::thread::ThreadId;
use crate::thread::message::SendMode;
use crate::ui::pane::Pane;

impl Shell {
    pub(in crate::ui) fn checking(&self) -> bool {
        self.checking || self.server == ServerState::Starting
    }

    pub(in crate::ui) fn check_again(&mut self, cx: &mut Context<Self>) {
        if self.checking() {
            return;
        }
        self.checking = self.connection.is_some();
        self.reconnect(cx);
        if !self.checking
            && let Some(pane) = self.active_pane().cloned()
        {
            pane.update(cx, |pane, cx| pane.retry(cx));
        }
        cx.notify();
    }

    pub(super) fn reconnect(&mut self, cx: &mut Context<Self>) {
        match &self.connection {
            Some(connection) => connection.send(Command::Refresh {}),
            None if self.server == ServerState::Starting => {}
            None => self.connect(cx),
        }
    }

    pub(super) fn connect(&mut self, cx: &mut Context<Self>) {
        self.connection = None;
        self.server = ServerState::Starting;
        self.link = Some(cx.spawn(async move |shell, cx| {
            let survey = cx.background_spawn(async { runtime::survey() }).await;
            let Ok(Some(events)) = shell.update(cx, |shell, cx| shell.start(survey, cx)) else {
                return;
            };
            Self::follow(&shell, events, cx).await;
        }));
        cx.notify();
    }

    #[cfg(test)]
    pub fn connect_by_hand(
        &mut self,
        events: Receiver<Event>,
        cx: &Context<Self>,
    ) -> Receiver<Command> {
        let (connection, commands) = Connection::by_hand();
        self.connection = Some(connection);
        self.link = Some(cx.spawn(async move |shell, cx| Self::follow(&shell, events, cx).await));
        commands
    }

    async fn follow(shell: &WeakEntity<Self>, events: Receiver<Event>, cx: &mut AsyncApp) {
        while let Ok(first) = events.recv_async().await {
            let batch: Vec<Event> = std::iter::once(first).chain(events.try_iter()).collect();
            if shell
                .update(cx, |shell, cx| shell.apply(batch, cx))
                .is_err()
            {
                return;
            }
        }
    }

    fn start(&mut self, survey: Survey, cx: &mut Context<Self>) -> Option<Receiver<Event>> {
        cx.notify();
        let runtime = survey.chosen().map(|runtime| runtime.path.clone());
        self.survey = survey;
        let Some(runtime) = runtime else {
            self.server = ServerState::RuntimeMissing;
            for pane in self.panes.values() {
                let missing = NotReady::RuntimeMissing(self.survey.clone());
                pane.update(cx, |pane, cx| pane.not_ready(missing, cx));
            }
            return None;
        };
        let (connection, events) = Connection::start(runtime, self.server_args.clone());
        self.connection = Some(connection);
        Some(events)
    }

    pub(super) fn offered(&mut self, harnesses: Vec<Harness>, cx: &mut Context<Self>) {
        self.server = ServerState::Running;
        self.checking = false;
        self.harnesses = harnesses;
        self.choose_harnesses(cx);
        self.equip_all(cx);
        self.refresh(cx);
    }

    pub(super) fn equip_all(&self, cx: &mut Context<Self>) {
        if self.server == ServerState::Running {
            for pane in self.panes.values() {
                self.equip(pane, cx);
            }
        }
    }

    pub(super) fn supply(&mut self, pane: &Entity<Pane>, cx: &mut Context<Self>) {
        match self.server {
            ServerState::Running => self.equip(pane, cx),
            ServerState::Starting => {}
            ServerState::Failed(_) => self.connect(cx),
            ServerState::RuntimeMissing => {
                let missing = NotReady::RuntimeMissing(self.survey.clone());
                pane.update(cx, |pane, cx| pane.not_ready(missing, cx));
            }
        }
    }

    pub(super) fn equip(&self, pane: &Entity<Pane>, cx: &mut Context<Self>) {
        let Some(record) = self.store.thread(pane.read(cx).thread().id) else {
            return;
        };
        if self.is_unknown(record) {
            pane.update(cx, |pane, cx| pane.close(cx));
            return;
        }
        let mut offered = self.harnesses.iter();
        let harness = offered
            .find(|harness| harness.id == record.harness)
            .cloned();
        let picked = self.store.saved().send_mode.get(&record.harness);
        let send_mode = picked.copied().unwrap_or_default();
        let connection = self.connection.clone();
        let names = Arc::new(Names::from(self.harnesses.as_slice()));
        let others = self.others_than(&record.harness);
        pane.update(cx, |pane, cx| {
            pane.know(names);
            pane.set_send_mode(send_mode, cx);
            pane.set_harness(harness, cx);
            pane.set_others(others, cx);
            pane.set_connection(connection, cx);
        });
    }

    pub(super) fn pick_send_mode(
        &mut self,
        thread: ThreadId,
        mode: SendMode,
        cx: &mut Context<Self>,
    ) {
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let harness = record.harness.clone();
        for (id, pane) in &self.panes {
            let record = self.store.thread(*id);
            if record.is_some_and(|record| record.harness == harness) {
                pane.update(cx, |pane, cx| pane.set_send_mode(mode, cx));
            }
        }
        self.store
            .change(cx, |saved| saved.send_mode.insert(harness, mode));
    }

    pub(super) fn lost(&mut self, reason: Failure, cx: &mut Context<Self>) {
        self.connection = None;
        self.checking = false;
        self.server = ServerState::Failed(reason.message.clone());
        cx.emit(ManualEvent::Lost);
        for pane in self.panes.values() {
            let reason = reason.clone();
            pane.update(cx, |pane, cx| {
                pane.set_connection(None, cx);
                pane.apply(Event::Closed { reason }, cx);
            });
        }
        self.drop_closed(cx);
    }
}
