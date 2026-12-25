mod common;

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use common::{Ui, launch};
use gpui::{
    AppContext, Bounds, DevicePixels, Entity, Font, FontId, FontMetrics, FontRun, GlyphId,
    LineLayout, Modifiers, NoopTextSystem, Pixels, PlatformTextSystem, RenderGlyphParams, Result,
    Size, TestAppContext, TestDispatcher, TextRenderingMode, div, prelude::*,
};
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent, FilterListToggled};
use ui_kit_gpui::glyph;

const LONG: &str = "a folder with a name far too long for its row, so it is cut off at the end";

struct Recorder {
    laid_out: Arc<Mutex<Vec<String>>>,
}

impl PlatformTextSystem for Recorder {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        NoopTextSystem.font_id(descriptor)
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        NoopTextSystem.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        NoopTextSystem.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        NoopTextSystem.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        NoopTextSystem.glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        NoopTextSystem.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        NoopTextSystem.rasterize_glyph(params, raster_bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.laid_out.lock().unwrap().push(text.to_string());
        NoopTextSystem.layout_line(text, font_size, runs)
    }

    fn recommended_rendering_mode(&self, font_id: FontId, size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(font_id, size)
    }
}

type Events = Rc<RefCell<Vec<FilterListEvent>>>;
type Toggles = Rc<RefCell<Vec<usize>>>;

fn open(
    cx: &mut TestAppContext,
    list: impl FnOnce(FilterList) -> FilterList,
    items: Vec<FilterItem>,
) -> (Ui<'_>, Entity<FilterList>, Events, Toggles) {
    let list = cx.new(|cx| list(FilterList::new("Search folders", cx)).with_items(items, cx));
    let (events, toggles) = (Events::default(), Toggles::default());
    let (event_log, toggle_log) = (events.clone(), toggles.clone());
    cx.update(|cx| {
        cx.subscribe(&list, move |_, e: &FilterListEvent, _| {
            event_log.borrow_mut().push(*e)
        })
        .detach();
        cx.subscribe(&list, move |_, e: &FilterListToggled, _| {
            toggle_log.borrow_mut().push(e.0)
        })
        .detach();
    });
    let shown = list.clone();
    let ui = launch(cx, 600.0, 500.0, move |_, _| {
        div().p_8().child(shown.clone()).into_any_element()
    });
    let focus = list.clone();
    ui.cx
        .update(|window, cx| focus.update(cx, |l, cx| l.focus(window, cx)));
    ui.cx.run_until_parked();
    (ui, list, events, toggles)
}

fn two() -> Vec<FilterItem> {
    vec![FilterItem::new("one"), FilterItem::new("two")]
}

fn click(ui: &mut Ui, row: &str, modifiers: Modifiers) {
    let at = ui.must(row).center();
    ui.cx.simulate_click(at, modifiers);
    ui.cx.run_until_parked();
}

#[gpui::test]
fn a_shift_click_toggles_a_row_and_the_list_stays_open(cx: &mut TestAppContext) {
    // TEST_POINT: a choice or a dismissal makes the owner close the list, so a toggle sends neither.
    let (mut ui, list, events, toggles) = open(cx, FilterList::with_toggles, two());
    click(&mut ui, "filter-row-1", Modifiers::shift());
    assert_eq!(*toggles.borrow(), [1]);
    assert!(events.borrow().is_empty(), "{:?}", events.borrow());
    assert_eq!(ui.cx.update(|_, cx| list.read(cx).selected()), Some(1));
    assert!(ui.bounds("filter-list").is_some());
}

#[gpui::test]
fn a_plain_click_and_enter_choose_in_a_list_with_toggles(cx: &mut TestAppContext) {
    // TEST_POINT: toggles must not take the ordinary way of picking one row.
    let (mut ui, _, events, toggles) = open(cx, FilterList::with_toggles, two());
    click(&mut ui, "filter-row-1", Modifiers::none());
    ui.press("enter");
    assert_eq!(*events.borrow(), [FilterListEvent::Chosen(1); 2]);
    assert!(toggles.borrow().is_empty());
}

#[gpui::test]
fn a_shift_click_chooses_in_a_list_without_toggles(cx: &mut TestAppContext) {
    // TEST_POINT: every other picker of the suite keeps its behaviour with Shift held.
    let (mut ui, _, events, toggles) = open(cx, |list| list, two());
    click(&mut ui, "filter-row-1", Modifiers::shift());
    assert_eq!(*events.borrow(), [FilterListEvent::Chosen(1)]);
    assert!(toggles.borrow().is_empty());
}

fn recorded(test: impl FnOnce(&mut TestAppContext, Arc<Mutex<Vec<String>>>)) {
    let laid_out = Arc::new(Mutex::new(Vec::new()));
    let text = Arc::new(Recorder {
        laid_out: laid_out.clone(),
    });
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text);
    test(&mut cx, laid_out);
    cx.run_until_parked();
    cx.quit();
}

#[test]
fn a_row_draws_its_glyph() {
    // TEST_POINT: the glyph tells a folder apart from the "Add folder" action.
    recorded(|cx, laid_out| {
        let items = vec![FilterItem::new("one").glyph(glyph::FOLDER)];
        open(cx, |list| list, items);
        let folder = glyph::FOLDER.to_string();
        assert!(laid_out.lock().unwrap().contains(&folder));
    });
}

#[test]
fn the_check_of_a_row_follows_its_item() {
    // TEST_POINT: the check is a painted path, seen here by the room it takes from a long label.
    recorded(|cx, laid_out| {
        let item = |checked| vec![FilterItem::new(LONG).checked(checked)];
        let (ui, list, ..) = open(cx, FilterList::with_toggles, item(false));
        let cut = || {
            let laid_out = laid_out.lock().unwrap();
            let is_cut = |text: &&String| text.starts_with("a folder") && text.ends_with('…');
            laid_out
                .iter()
                .rfind(is_cut)
                .map(|text| text.chars().count())
        };
        let unchecked = cut().expect("the label is cut");
        let mut set = |checked| {
            laid_out.lock().unwrap().clear();
            ui.cx
                .update(|_, cx| list.update(cx, |l, cx| l.set_items(item(checked), cx)));
            ui.cx.run_until_parked();
            cut().expect("the label is cut again")
        };
        assert!(set(true) < unchecked);
        assert_eq!(set(false), unchecked);
    });
}
