use serde_json::Value;

use super::app::App;

impl App {
    pub fn click_on(&mut self, selector: &str) {
        let bounds = self.bounds(selector);
        let bounds = bounds.unwrap_or_else(|| panic!("nothing is drawn for {selector}"));
        self.click_at(bounds.center(), 1);
    }

    pub fn wake(&mut self) {
        self.type_text("w");
        self.press("backspace");
        assert_eq!(self.message(), "");
    }

    pub fn starts_turn(&mut self, text: &str) {
        self.type_text(text);
        self.press("enter");
        assert!(self.shows("button \"Stop\""), "{}", self.shown());
    }

    pub fn told(&mut self, method: &str, field: &str) -> Vec<Value> {
        self.settle();
        let told = self.hand.heard(method);
        told.into_iter()
            .map(|mut told| told[field].take())
            .collect()
    }
}
