use super::entities::{StoredApparatus, StoredStanding};
use crate::store::standing::{Apparatus, Standing};
use crate::thread::ThreadId;

impl From<Standing> for StoredStanding {
    fn from(standing: Standing) -> Self {
        match standing {
            Standing::Waiting => Self::Waiting,
            Standing::Working => Self::Working,
            Standing::Question => Self::Question,
            Standing::Result => Self::Result,
            Standing::Reply => Self::Reply,
            Standing::Stopped => Self::Stopped,
            Standing::Failed => Self::Failed,
            Standing::Done => Self::Done,
        }
    }
}

impl From<StoredStanding> for Standing {
    fn from(stored: StoredStanding) -> Self {
        match stored {
            StoredStanding::Waiting => Self::Waiting,
            StoredStanding::Working => Self::Working,
            StoredStanding::Question => Self::Question,
            StoredStanding::Result => Self::Result,
            StoredStanding::Reply => Self::Reply,
            StoredStanding::Stopped => Self::Stopped,
            StoredStanding::Failed => Self::Failed,
            StoredStanding::Done => Self::Done,
        }
    }
}

impl From<Apparatus> for StoredApparatus {
    fn from(apparatus: Apparatus) -> Self {
        Self {
            is_on: apparatus.is_on,
            main: apparatus.main.map(|main| main.0),
        }
    }
}

impl From<StoredApparatus> for Apparatus {
    fn from(stored: StoredApparatus) -> Self {
        Self {
            is_on: stored.is_on,
            main: stored.main.map(ThreadId),
        }
    }
}
