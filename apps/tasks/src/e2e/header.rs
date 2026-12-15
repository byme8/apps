use gpui::{TestAppContext, px};
use ui_kit_gpui::table::{LABEL_LINE, TOTAL_LINE, TOTALS_HEADER_HEIGHT};

use super::fixture::{Folder, desktop, snapshot};
use super::launch;
use crate::tree::Column;

// TEST_POINT: the Processes header carries a totals line under each label; a header row shorter than label plus totals clips the totals, so every column's header must be tall enough to hold both lines.
#[gpui::test]
fn header_totals_fit_inside_the_header(cx: &mut TestAppContext) {
    let folder = Folder::new("header-totals");
    let mut app = launch(cx, &folder, snapshot(desktop()));

    for column in Column::ALL {
        let selector = format!("sort {}", column.key());
        let b = app
            .bounds(&selector)
            .unwrap_or_else(|| panic!("nothing rendered for {selector:?}"));
        assert!(
            b.size.height >= px(LABEL_LINE + TOTAL_LINE),
            "{selector:?} is {:?} tall, too short for its label and totals line",
            b.size.height
        );
        assert!(
            b.size.height >= px(TOTALS_HEADER_HEIGHT - 1.0),
            "{selector:?} is {:?} tall, shorter than the totals header {TOTALS_HEADER_HEIGHT}",
            b.size.height
        );
    }
}
