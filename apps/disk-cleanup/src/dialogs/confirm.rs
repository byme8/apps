use gpui::{AnyElement, Context, Window, prelude::*};

use super::focus::{Item, focusable, on_confirm_tab};
use crate::app::{Action, DiskView};
use crate::ops::format_size;
use crate::theme;
use ui_kit_gpui::dialog::{self as kit, checkbox};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{button, labelled, primary_button};

pub(super) fn confirm(
    view: &DiskView,
    alpha: f32,
    window: &Window,
    cx: &mut Context<DiskView>,
) -> Option<AnyElement> {
    let s = &view.state;
    let handles = &view.dialogs.items;
    let (pending, tree) = (s.pending_delete.as_ref()?, s.tree.as_ref()?);
    let n = pending.items.len();
    let noun = if n == 1 { "item" } else { "items" };
    let title = if pending.permanent {
        format!("Delete {n} {noun} permanently?")
    } else {
        format!("Move {n} {noun} to the Recycle Bin?")
    };
    let risky = s.pending_risky();
    let can = s.can_confirm() && !s.busy();

    let items = pending.items.iter().map(|&i| {
        (
            tree.path(i).display().to_string(),
            format_size(tree.get(i).size),
        )
    });
    let mut body = kit::confirm_panel("confirm-dialog", title)
        .child(kit::subtitle(format!(
            "This frees about {}.",
            format_size(s.pending_total())
        )))
        .child(kit::item_list("confirm-items", items));

    if !risky.is_empty() {
        let warning = kit::warning(
            "These look like system or profile folders. \
             Deleting them can break Windows or your apps:",
            risky.iter().map(|p| p.display().to_string()),
        );
        let risky_box = checkbox(
            "confirm-risky",
            "I understand, delete them anyway",
            pending.confirm_risky,
        );
        body = body.child(warning).child(focusable(
            risky_box,
            Item::Risky,
            &handles[Item::Risky.slot()],
            window,
            cx,
        ));
    }

    let permanent = pending.permanent;
    let permanent_box = checkbox(
        "confirm-permanent",
        "Delete permanently, skipping the Recycle Bin",
        permanent,
    );
    body = body.child(focusable(
        permanent_box,
        Item::Permanent,
        &handles[Item::Permanent.slot()],
        window,
        cx,
    ));

    let (action, fill) = if permanent {
        ("Delete permanently", theme::palette().danger)
    } else {
        ("Move to Recycle Bin", theme::palette().accent)
    };
    let mut go = labelled(primary_button("confirm-go", action, fill, can), action);
    go = go.debug_selector(|| "confirm go".into());
    if can {
        go = focusable(go, Item::Go, &handles[Item::Go.slot()], window, cx);
    }
    let cancel = labelled(button("confirm-cancel", "Cancel", true), "Cancel");
    body = body.on_key_down(cx.listener(on_confirm_tab)).child(
        kit::actions()
            .child(focusable(
                cancel,
                Item::Cancel,
                &handles[Item::Cancel.slot()],
                window,
                cx,
            ))
            .child(go),
    );

    Some(
        kit::backdrop(
            "confirm-backdrop",
            alpha,
            body.inspect_as("confirm-dialog").layer(),
        )
        .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::CancelDelete, cx)))
        .inspect_as("confirm backdrop")
        .layer()
        .into_any_element(),
    )
}
