use crate::webcam_frame::Frame;

pub struct Latest {
    tx: flume::Sender<Frame>,
    stale: flume::Receiver<Frame>,
}

pub fn channel() -> (Latest, flume::Receiver<Frame>) {
    let (tx, rx) = flume::bounded(1);
    let stale = rx.clone();
    (Latest { tx, stale }, rx)
}

impl Latest {
    pub fn wanted(&self) -> bool {
        self.tx.receiver_count() > 1
    }

    pub fn push(&self, frame: Frame) {
        if let Err(flume::TrySendError::Full(frame)) = self.tx.try_send(frame) {
            self.stale.try_recv().ok();
            self.tx.try_send(frame).ok();
        }
    }
}
