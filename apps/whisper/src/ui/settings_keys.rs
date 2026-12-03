use gpui::{ClickEvent, Context, DismissEvent, Div, SharedString, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::{STRONG, fonts, palette, radius, space, text};
use ui_kit_gpui::widgets::{KEYCAP_GAP, button, keycap};

use crate::input::{Hotkey, HotkeyOwner, HotkeyRejection, Modifier};
use crate::language::Language;
use crate::ui::settings_window::{CELL_PAD, SettingsWindow, card, row, section, small_dim};

const NAME_WIDTH: f32 = 150.0;
const CHIP_GAP: f32 = 6.0;

pub fn hotkey_caps(hotkey: &Hotkey) -> Div {
    let mut caps = div().flex().flex_none().items_center().gap(px(KEYCAP_GAP));
    for modifier in hotkey.modifiers.iter() {
        caps = caps.child(keycap(modifier.label()));
    }
    if let Some(key) = hotkey.key {
        caps = caps.child(keycap(key.label()));
    }
    caps
}

fn owner_name(owner: HotkeyOwner) -> String {
    match owner {
        HotkeyOwner::Profile(language) => format!("{} dictation key", language.display_name()),
        HotkeyOwner::MonitoringToggle => "pause key".to_owned(),
    }
}

fn rejection_note(rejection: &HotkeyRejection) -> String {
    match rejection {
        HotkeyRejection::Empty { owner } => format!("The {} cannot be empty.", owner_name(*owner)),
        HotkeyRejection::Overlap {
            conflicting_owner, ..
        } => {
            format!(
                "Not changed: it overlaps the {}.",
                owner_name(*conflicting_owner)
            )
        }
    }
}

impl SettingsWindow {
    pub fn keys_section(&mut self, cx: &mut Context<Self>) -> Div {
        let settings = self.model.read(cx).settings.clone();
        let mut list = card();
        for (index, language) in Language::ALL.into_iter().enumerate() {
            list = list.child(self.profile_rows(index, language, cx));
        }
        let pause = row(false)
            .child(div().w(px(NAME_WIDTH)).flex_none().child("Pause or resume"))
            .child(hotkey_caps(&settings.monitoring_toggle));
        let p = palette();
        section(
            "Dictation keys",
            self.note
                .clone()
                .map(|n| div().text_color(p.danger_text).child(n)),
        )
        .child(list.child(pause))
    }

    fn profile_rows(&mut self, index: usize, language: Language, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let profile = self.model.read(cx).settings.profile(language).clone();
        let change = button(("hotkey-change", index), "Change...", true).on_click(cx.listener(
            move |this: &mut Self, event: &ClickEvent, window, cx| {
                this.open_hotkey_menu(language, event, window, cx)
            },
        ));
        let head = row(index == 0)
            .child(
                div()
                    .w(px(NAME_WIDTH))
                    .flex_none()
                    .font_weight(STRONG)
                    .text_color(p.text_strong)
                    .child(language.display_name()),
            )
            .child(div().flex_1().child(hotkey_caps(&profile.hotkey)))
            .child(change);
        let mut chips = div().flex().flex_wrap().gap(px(CHIP_GAP));
        for (term_index, term) in profile.vocabulary.iter().enumerate() {
            chips = chips.child(self.chip(language, index * 10_000 + term_index, term, cx));
        }
        let field = self.new_terms[index].clone();
        let add = button(("term-add", index), "Add", true).on_click(
            cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| this.add_term(language, cx)),
        );
        let count = match profile.vocabulary.len() {
            1 => "1 term the model is told to expect".to_owned(),
            n => format!("{n} terms the model is told to expect"),
        };
        let vocabulary = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .px(px(CELL_PAD))
            .pb(px(CELL_PAD))
            .child(small_dim(count))
            .child(chips)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::ITEM_X))
                    .child(div().flex_1().child(field))
                    .child(add),
            );
        div().flex().flex_col().child(head).child(vocabulary)
    }

    fn chip(&self, language: Language, id: usize, term: &str, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let owned = term.to_owned();
        let remove = div()
            .id(("term-remove", id))
            .cursor_pointer()
            .font_family(fonts(cx).icons.clone())
            .text_size(px(text::SMALL))
            .text_color(p.text_dim)
            .hover(|s| s.text_color(p.text_strong))
            .child(glyph::X.to_string())
            .on_click(cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                let term = owned.clone();
                this.change_settings(cx, |settings| {
                    settings
                        .profile_mut(language)
                        .vocabulary
                        .retain(|t| *t != term)
                });
            }));
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .pl(px(8.0))
            .pr(px(6.0))
            .h(px(24.0))
            .rounded(px(radius::BUTTON))
            .bg(p.raised)
            .child(SharedString::from(term.to_owned()))
            .child(remove)
    }

    pub fn add_term(&mut self, language: Language, cx: &mut Context<Self>) {
        let index = Language::ALL
            .iter()
            .position(|l| *l == language)
            .unwrap_or(0);
        let field = self.new_terms[index].clone();
        let term = field.read(cx).text().trim().to_owned();
        if term.is_empty() {
            return;
        }
        self.change_settings(cx, |settings| {
            let vocabulary = &mut settings.profile_mut(language).vocabulary;
            if !vocabulary.contains(&term) {
                vocabulary.push(term);
            }
        });
        field.update(cx, |field, cx| field.set_text("", cx));
    }

    fn open_hotkey_menu(
        &mut self,
        language: Language,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.model.read(cx).settings.profile(language).hotkey;
        let this = cx.entity().downgrade();
        let items = Modifier::ALL
            .into_iter()
            .map(|modifier| {
                let this = this.clone();
                let hotkey = Hotkey::modifier(modifier);
                MenuItem::action(modifier.label(), true, move |_, cx| {
                    let _ = this.update(cx, |this, cx| this.assign_hotkey(language, hotkey, cx));
                })
                .checked(hotkey == current)
            })
            .collect();
        let menu = cx.new(|cx| ContextMenu::new(event.position(), items, window, cx));
        let dismissed = cx.subscribe(&menu, |this: &mut Self, _, _: &DismissEvent, cx| {
            this.hotkey_menu = None;
            cx.notify();
        });
        self.hotkey_menu = Some((menu, dismissed));
        cx.notify();
    }

    fn assign_hotkey(&mut self, language: Language, hotkey: Hotkey, cx: &mut Context<Self>) {
        let assignments = self.model.read(cx).settings.assignments();
        match assignments.assigning(hotkey, HotkeyOwner::Profile(language)) {
            Ok(next) => {
                self.note = None;
                self.change_settings(cx, |settings| settings.set_assignments(next));
            }
            Err(rejection) => self.note = Some(rejection_note(&rejection).into()),
        }
        cx.notify();
    }
}
