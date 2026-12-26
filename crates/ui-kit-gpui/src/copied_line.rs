use gpui::ClipboardItem;

const WHOLE_LINE: &str = "ui-kit-whole-line";

pub(crate) fn copied_line(line: &str) -> ClipboardItem {
    ClipboardItem::new_string_with_metadata(format!("{line}\n"), WHOLE_LINE.to_owned())
}

pub(crate) fn is_copied_line(item: &ClipboardItem) -> bool {
    item.metadata().is_some_and(|kind| kind == WHOLE_LINE)
}
