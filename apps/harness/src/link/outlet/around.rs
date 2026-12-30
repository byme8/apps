use super::only::Only;
use crate::link::around::cited::Citation;
use crate::link::around::details::{Details, RunFoot};
use crate::link::around::side_panel::{SidePanel, SideText};
use crate::link::change::Change;

#[derive(Default)]
pub struct Around {
    pub side_panel: Option<SidePanel>,
    pub side_text: Option<SideText>,
    pub side_panel_width: Option<u32>,
    pub is_hidden: bool,
    pub details: Option<Details>,
    pub foot: Option<RunFoot>,
    pub citations: Vec<Citation>,
}

#[derive(Default)]
pub struct Sent {
    side_panel: Only<(Option<SidePanel>, Option<u32>)>,
    side_text: Only<Option<SideText>>,
    details: Only<(bool, Option<Details>)>,
    foot: Only<Option<RunFoot>>,
    citations: Only<Vec<Citation>>,
}

impl Sent {
    pub fn changes(&mut self, now: &Around) -> Vec<Change> {
        let panel = (now.side_panel.clone(), now.side_panel_width);
        let panel = self.side_panel.changed(&panel);
        let text = self.side_text.changed(&now.side_text);
        let details = self.details.changed(&(now.is_hidden, now.details.clone()));
        let foot = self.foot.changed(&now.foot);
        let citations = self.citations.changed(&now.citations);
        let changes = [
            panel.map(|(panel, width)| Change::SidePanel { panel, width }),
            text.map(|text| Change::SidePanelText {
                text: text.map(|text| text.text),
            }),
            details.map(|(is_hidden, details)| Change::Details { is_hidden, details }),
            foot.map(|foot| Change::Run { foot }),
            citations.map(|citations| Change::Citations { citations }),
        ];
        changes.into_iter().flatten().collect()
    }
}
