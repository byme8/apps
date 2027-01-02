use super::entities::{StoredApparatus, StoredPlacedBy, StoredStanding};
use crate::store::standing::{Apparatus, PlacedBy, Standing};
use crate::thread::ThreadId;

impl From<Standing> for StoredStanding {
    fn from(standing: Standing) -> Self {
        match standing {
            Standing::Waiting => Self::Waiting,
            Standing::Working => Self::Working,
            Standing::Reply => Self::Reply,
            Standing::Ready => Self::Ready,
            Standing::Decide => Self::Decide,
            Standing::Check => Self::Check,
            Standing::Parked => Self::Parked,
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
            StoredStanding::Reply => Self::Reply,
            StoredStanding::Ready => Self::Ready,
            StoredStanding::Decide => Self::Decide,
            StoredStanding::Check => Self::Check,
            StoredStanding::Parked => Self::Parked,
            StoredStanding::Stopped => Self::Stopped,
            StoredStanding::Failed => Self::Failed,
            StoredStanding::Done => Self::Done,
        }
    }
}

impl From<PlacedBy> for StoredPlacedBy {
    fn from(by: PlacedBy) -> Self {
        match by {
            PlacedBy::Agent => Self::Agent,
            PlacedBy::Model => Self::Model,
            PlacedBy::User => Self::User,
        }
    }
}

impl From<StoredPlacedBy> for PlacedBy {
    fn from(stored: StoredPlacedBy) -> Self {
        match stored {
            StoredPlacedBy::Agent => Self::Agent,
            StoredPlacedBy::Model => Self::Model,
            StoredPlacedBy::User => Self::User,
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
