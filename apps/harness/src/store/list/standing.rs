use super::entities::{
    StoredApparatus, StoredAwaited, StoredBriefing, StoredOrigin, StoredPlacedBy, StoredStanding,
    StoredTask, StoredToldTask,
};
use crate::store::standing::{
    Apparatus, Awaited, Briefing, Origin, PlacedBy, Standing, Task, ToldTask,
};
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
            is_returned: false,
        }
    }
}

impl From<Task> for StoredTask {
    fn from(task: Task) -> Self {
        let after = task.after.into_iter().map(|awaited| StoredAwaited {
            thread: awaited.thread.0,
            title: awaited.title,
            is_done: awaited.is_done,
        });
        Self {
            after: after.collect(),
            forked_from: task.forked_from.map(|origin| StoredOrigin {
                thread: origin.thread.0,
                title: origin.title,
            }),
        }
    }
}

impl From<StoredTask> for Task {
    fn from(stored: StoredTask) -> Self {
        let after = stored.after.into_iter().map(|awaited| Awaited {
            thread: ThreadId(awaited.thread),
            title: awaited.title,
            is_done: awaited.is_done,
        });
        Self {
            after: after.collect(),
            forked_from: stored.forked_from.map(|origin| Origin {
                thread: ThreadId(origin.thread),
                title: origin.title,
            }),
        }
    }
}

impl StoredBriefing {
    pub fn of(briefing: &Briefing) -> Option<Self> {
        let tasks = briefing.tasks.iter().map(|(thread, task)| StoredToldTask {
            thread: thread.0,
            title: task.title.clone(),
            told: task.told.clone(),
            is_sure: task.is_sure,
        });
        (*briefing != Briefing::default()).then(|| Self {
            instructions: briefing.instructions,
            tasks: tasks.collect(),
        })
    }
}

impl From<StoredBriefing> for Briefing {
    fn from(stored: StoredBriefing) -> Self {
        let tasks = stored.tasks.into_iter().map(|task| {
            let told = ToldTask {
                title: task.title,
                told: task.told,
                is_sure: task.is_sure,
            };
            (ThreadId(task.thread), told)
        });
        Self {
            instructions: stored.instructions,
            tasks: tasks.collect(),
        }
    }
}
