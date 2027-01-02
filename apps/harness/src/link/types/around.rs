use ts_rs::{Config, TS};

use super::declared;
use crate::link::around::cited::{Citation, Cited, Citing, Got, LineSide, Topic};
use crate::link::around::details::{
    Details, NotesOf, PinKind, PinnedItem, Repo, RunFoot, RunState, StartedBy, SubAgent, Usage,
    Web, Work, WorkKind,
};
use crate::link::around::large::{Large, View};
use crate::link::around::side_panel::{SidePanel, SidePanelAct, SideShown, SideView};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        View,
        Large,
        RunState,
        SubAgent,
        WorkKind,
        Work,
        StartedBy,
        NotesOf,
        Web,
        Repo,
        Usage,
        PinKind,
        PinnedItem,
        Details,
        RunFoot,
        LineSide,
        Cited,
        Citing,
        Citation,
        Got,
        Topic,
        SidePanel,
        SidePanelAct,
        SideShown,
        SideView
    ]
}
