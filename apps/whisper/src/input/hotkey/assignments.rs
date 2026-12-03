use crate::input::hotkey::{Hotkey, HotkeyAssignments, HotkeyOwner, HotkeyRejection};
use crate::language::Language;

impl HotkeyAssignments {
    pub fn assigning(
        &self,
        hotkey: Hotkey,
        owner: HotkeyOwner,
    ) -> Result<HotkeyAssignments, HotkeyRejection> {
        if hotkey.is_empty() {
            return Err(HotkeyRejection::Empty { owner });
        }
        if self.get(owner) == hotkey {
            return Ok(*self);
        }

        let mut proposed = *self;
        if let Some(partner) = self.owner_of(&hotkey).filter(|partner| *partner != owner) {
            proposed.set(partner, self.get(owner));
        }
        proposed.set(owner, hotkey);

        let violation = HotkeyOwner::ALL
            .into_iter()
            .filter(|other| *other != owner)
            .find(|other| proposed.get(owner).overlaps(&proposed.get(*other)));
        match violation {
            Some(conflicting_owner) => Err(HotkeyRejection::Overlap {
                owner,
                proposed: hotkey,
                conflicting_owner,
                conflicting: proposed.get(conflicting_owner),
            }),
            None => Ok(proposed),
        }
    }

    fn set(&mut self, owner: HotkeyOwner, hotkey: Hotkey) {
        match owner {
            HotkeyOwner::Profile(Language::Ukrainian) => self.ukrainian = hotkey,
            HotkeyOwner::Profile(Language::English) => self.english = hotkey,
            HotkeyOwner::MonitoringToggle => self.monitoring_toggle = hotkey,
        }
    }

    pub fn is_valid(&self) -> bool {
        HotkeyOwner::ALL.iter().enumerate().all(|(index, owner)| {
            let mine = self.get(*owner);
            !mine.is_empty()
                && HotkeyOwner::ALL[index + 1..].iter().all(|other| {
                    let theirs = self.get(*other);
                    mine != theirs && !mine.overlaps(&theirs)
                })
        })
    }
}
